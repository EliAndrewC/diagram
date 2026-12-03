//! THE CARRY'S FILINGS COMMITTED ALONE (468 T117; lane-125, 2026-12-03 ~07:40Z and ~08:25Z): the fix-up check's carry
//! (`make tier-review DO=fixed`, run by the headless `tier-cycle` in the coordinator's tree) filed its task lines there - each
//! feature's tasks.md and plan.md - and left them uncommitted, so the session filed them by hand (`make file-staged`) twice in one
//! night. So the carry commits what it wrote, and only that, onto the tree's HEAD - the `tier-cycle`'s `make file-staged COMMITTED=1`
//! then files that HEAD onto `staging` (or the session's next filing does, where the session ran the record itself).
//!
//! WHAT IT WROTE, NOT THE FILE: each file it touches is read before its first filing ([`Before::take`]) and its change since -
//! before to now - laid onto HEAD's text by `git merge-file` (a three-way merge: HEAD's, the text before, the text now), so another
//! writer's uncommitted edit of the same tasks.md stays in the tree, uncommitted, as `make ledger-owed COMMIT=` leaves another
//! cycle's rows (467 T42, `own_commit.rs`, whose private index and compare-and-swap of HEAD this follows). A merge that does not
//! apply cleanly commits nothing and says so; the lines stay written.

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

/// The files a carry is about to write, each as it read before: its path from the tree's top and its text.
#[derive(Default)]
pub(super) struct Before(Vec<(String, String)>);

impl Before {
    /// `feature`'s tasks.md and plan.md under `tree`, read where not read yet.
    pub(super) fn take(&mut self, tree: &Path, feature: &str) {
        let Some(top) = top(tree) else { return };
        let Some(dir) = l7r_gate_task::tick::spec_dir(&top, feature) else {
            return;
        };
        for name in ["tasks.md", "plan.md"] {
            let path = dir.join(name);
            let rel = path
                .strip_prefix(&top)
                .map(|r| r.to_string_lossy().into_owned());
            let Ok(rel) = rel else { continue };
            if !self.0.iter().any(|(r, _)| *r == rel) {
                let text = std::fs::read_to_string(&path).unwrap_or_default();
                self.0.push((rel, text));
            }
        }
    }
}

/// `git -C dir args`, `stdin` fed and the index `index` where given: its stdout, or why it failed.
fn git(dir: &Path, args: &[&str], stdin: &str, index: Option<&Path>) -> Result<String, String> {
    let mut cmd = Command::new("git");
    cmd.arg("-C").arg(dir).args(args);
    if let Some(i) = index {
        cmd.env("GIT_INDEX_FILE", i);
    }
    cmd.stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let said = |e: std::io::Error| format!("git {}: {e}", args.join(" "));
    let mut child = cmd.spawn().map_err(said)?;
    let fed = child.stdin.take().map_or(Ok(()), |mut i| {
        std::io::Write::write_all(&mut i, stdin.as_bytes())
    });
    let done = child.wait_with_output().and_then(|d| fed.map(|()| d));
    let done = done.map_err(said)?;
    if done.status.success() {
        return Ok(String::from_utf8_lossy(&done.stdout).into_owned());
    }
    Err(format!(
        "git {}: {}",
        args.join(" "),
        String::from_utf8_lossy(&done.stderr).trim()
    ))
}

/// The tree's top, where it is a repository's.
fn top(tree: &Path) -> Option<PathBuf> {
    let out = git(tree, &["rev-parse", "--show-toplevel"], "", None).ok()?;
    Some(PathBuf::from(out.trim()))
}

/// HEAD's `ours` with `base` -> `theirs` laid on it, by `git merge-file` over three files in `scratch`; why not, where it conflicts.
fn merged(scratch: &Path, ours: &str, base: &str, theirs: &str) -> Result<String, String> {
    let files = ["ours", "base", "theirs"]
        .map(|n| scratch.join(format!("l7r-carry-{}-{n}", std::process::id())));
    for (f, text) in files.iter().zip([ours, base, theirs]) {
        std::fs::write(f, text).map_err(|e| format!("{}: {e}", f.display()))?;
    }
    let names = files.each_ref().map(|f| f.to_string_lossy().into_owned());
    let out = git(
        scratch,
        &["merge-file", "-p", &names[0], &names[1], &names[2]],
        "",
        None,
    );
    for f in &files {
        let _ = std::fs::remove_file(f);
    }
    out.map_err(|_| {
        "its lines do not lay cleanly onto HEAD's text beside another uncommitted edit".to_owned()
    })
}

/// What `before` changed to in `tree`, committed alone onto HEAD as `message` (the module's doc): the commit's short id, None where
/// nothing changed.
///
/// # Errors
///
/// No repository, a change that does not lay cleanly on HEAD, a git step refused, or HEAD moved under the commit.
pub(super) fn commit(
    tree: &Path,
    before: &Before,
    message: &str,
) -> Result<Option<String>, String> {
    if before.0.is_empty() {
        return Ok(None);
    }
    let top = top(tree).ok_or_else(|| format!("{} is in no repository", tree.display()))?;
    let gitdir = PathBuf::from(git(&top, &["rev-parse", "--absolute-git-dir"], "", None)?.trim());
    let head = git(&top, &["rev-parse", "--verify", "HEAD"], "", None)?
        .trim()
        .to_owned();
    let mut blobs = Vec::new();
    for (rel, was) in &before.0 {
        let now = std::fs::read_to_string(top.join(rel)).unwrap_or_default();
        if now == *was {
            continue;
        }
        let at_head = git(&top, &["show", &format!("{head}:{rel}")], "", None).unwrap_or_default();
        let text = merged(&gitdir, &at_head, was, &now).map_err(|why| format!("{rel}: {why}"))?;
        let blob = git(&top, &["hash-object", "-w", "--stdin"], &text, None)?
            .trim()
            .to_owned();
        blobs.push((rel.as_str(), blob));
    }
    if blobs.is_empty() {
        return Ok(None);
    }
    let made = on_head(&top, &gitdir, &head, &blobs, message)?;
    let made = made.trim();
    // the shared index follows where it held HEAD's text; one staged by another writer stays theirs
    for (rel, blob) in &blobs {
        let staged = git(
            &top,
            &["rev-parse", "--verify", "-q", &format!(":{rel}")],
            "",
            None,
        )
        .unwrap_or_default();
        let was = git(
            &top,
            &["rev-parse", "--verify", "-q", &format!("{head}:{rel}")],
            "",
            None,
        )
        .unwrap_or_default();
        let info = format!("100644,{blob},{rel}");
        let follow = ["update-index", "--add", "--cacheinfo", &info];
        (staged.trim() == was.trim())
            .then(|| git(&top, &follow, "", None))
            .transpose()?;
    }
    git(&top, &["rev-parse", "--short", made], "", None).map(|s| Some(s.trim().to_owned()))
}

/// `blobs` (each path and its blob) committed on `head` through a private index, and HEAD moved there from `head` alone (a
/// compare-and-swap): the commit.
fn on_head(
    top: &Path,
    gitdir: &Path,
    head: &str,
    blobs: &[(&str, String)],
    message: &str,
) -> Result<String, String> {
    let index = gitdir.join(format!("l7r-carry-{}.index", std::process::id()));
    let built = git(top, &["read-tree", head], "", Some(&index)).and_then(|_| {
        for (rel, blob) in blobs {
            let info = format!("100644,{blob},{rel}");
            git(
                top,
                &["update-index", "--add", "--cacheinfo", &info],
                "",
                Some(&index),
            )?;
        }
        git(top, &["write-tree"], "", Some(&index))
    });
    let _ = std::fs::remove_file(&index);
    let made = built.and_then(|tree| {
        let parent = ["commit-tree", tree.trim(), "-p", head, "-F", "-"];
        git(top, &parent, message, None)
    })?;
    // a HEAD another writer moved meanwhile is left as it stands, the lines written, uncommitted
    let swap = [
        "update-ref",
        "-m",
        "tier review: the carry's own filings (468 T117)",
        "HEAD",
        made.trim(),
        head,
    ];
    let moved = git(top, &swap, "", None);
    moved.map_or_else(
        |_| Err("HEAD moved under the commit".to_owned()),
        |_| Ok(made),
    )
}

#[cfg(test)]
mod tests;
