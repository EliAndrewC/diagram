//! THE CARRY'S FILINGS COMMITTED ALONE (468 T117; lane-125, 2026-12-03 ~07:40Z and ~08:25Z): the fix-up check's carry
//! (`make tier-review DO=fixed`, run by the headless `tier-cycle` in the coordinator's tree) filed its task lines there - each
//! feature's tasks.md and plan.md - and left them uncommitted, so the session filed them by hand (`make file-staged`) twice in one
//! night. So the carry commits what it wrote, and only that, onto the tree's HEAD - the `tier-cycle`'s `make file-staged COMMITTED=1`
//! then files that HEAD onto `staging` (or the session's next filing does, where the session ran the record itself).
//!
//! WHAT IT WROTE, NOT THE FILE: each filing names the exact text it put into each file (`task_add::cli_wrote`, [`Wrote::add`]), and
//! that text alone - the file now without it to the file now - is laid onto HEAD's text by `git merge-file` (a three-way merge:
//! HEAD's, the text now less the carry's, the text now; where that
//! calls an insertion beside the other writer's a conflict, the inserted lines put beside their line, `land`'s `lay`, 468 T139), so another
//! writer's uncommitted edit of the same tasks.md stays in the tree, uncommitted, as `make ledger-owed COMMIT=` leaves another
//! cycle's rows (467 T42, `own_commit.rs`, whose private index and compare-and-swap of HEAD this follows). A merge that does not
//! apply cleanly commits nothing and says so; the lines stay written.

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

/// The text the carry's filings wrote, by file: its path from the tree's top and each text a filing put into it; and why a filing's
/// file could not be placed under the tree's top, which [`commit`] refuses.
#[derive(Default)]
pub(super) struct Wrote {
    files: Vec<(String, Vec<String>)>,
    astray: Vec<String>,
}

impl Wrote {
    /// `text`, which a filing put into the file at `path` under `tree`; where the tree is in no repository or the path is outside
    /// its top, why, in place of the file.
    pub(super) fn add(&mut self, tree: &Path, path: &Path, text: String) {
        let at = |p: &Path| p.canonicalize().unwrap_or_else(|_| p.to_path_buf());
        let rel = top(tree).and_then(|top| {
            at(path)
                .strip_prefix(at(&top))
                .ok()
                .map(|r| r.to_string_lossy().into_owned())
        });
        let Some(rel) = rel else {
            let why = format!(
                "{} is not under the top of {}'s repository",
                path.display(),
                tree.display()
            );
            return self.astray.push(why);
        };
        match self.files.iter_mut().find(|(r, _)| *r == rel) {
            Some((_, texts)) => texts.push(text),
            None => self.files.push((rel, vec![text])),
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

/// HEAD's `ours` with `base` -> `theirs` laid on it (`land`'s `lay`: a three-way merge, else the carry's inserted lines put beside
/// their line, 468 T139), its sides written in `scratch`; why not, where neither lays it.
fn merged(scratch: &Path, ours: &str, base: &str, theirs: &str) -> Result<String, String> {
    l7r_gate_land::land::lay::lay(scratch, ours, base, theirs)?.ok_or_else(|| {
        "its lines do not lay cleanly onto HEAD's text beside another uncommitted edit".to_owned()
    })
}

/// The text `wrote` names, committed alone onto HEAD as `message` (the module's doc): the commit's short id, None where it names
/// none.
///
/// # Errors
///
/// A file astray ([`Wrote::add`]), no repository, a text no longer in its file as written, a change that does not lay cleanly on HEAD, a git step refused, or HEAD moved under the commit.
pub(super) fn commit(tree: &Path, wrote: &Wrote, message: &str) -> Result<Option<String>, String> {
    if !wrote.astray.is_empty() {
        return Err(wrote.astray.join("; "));
    }
    if wrote.files.is_empty() {
        return Ok(None);
    }
    let top = top(tree).ok_or_else(|| format!("{} is in no repository", tree.display()))?;
    let gitdir = PathBuf::from(git(&top, &["rev-parse", "--absolute-git-dir"], "", None)?.trim());
    // never on a commit a filing has HEAD at mid-run (477 T211): the tree's commit lock, held to the index's follow below
    let lock = l7r_gate_reviews::reviews::clone_lock::held(
        &top,
        "make tier-review's carry",
        l7r_gate_reviews::reviews::clone_lock::WAIT,
    )?;
    let head = git(&top, &["rev-parse", "--verify", "HEAD"], "", None)?
        .trim()
        .to_owned();
    let mut blobs = Vec::new();
    for (rel, texts) in &wrote.files {
        let now = std::fs::read_to_string(top.join(rel)).unwrap_or_default();
        // the file now less the carry's own text: another writer's edits, made before or while it filed, are on both sides
        let was = without(&now, texts).ok_or_else(|| format!("{rel}: the carry's lines are no longer in it as written - another writer edited them"))?;
        let at_head = git(&top, &["show", &format!("{head}:{rel}")], "", None).unwrap_or_default();
        let text = merged(&gitdir, &at_head, &was, &now).map_err(|why| format!("{rel}: {why}"))?;
        let blob = git(&top, &["hash-object", "-w", "--stdin"], &text, None)?
            .trim()
            .to_owned();
        blobs.push((rel.as_str(), blob));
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
    drop(lock);
    git(&top, &["rev-parse", "--short", made], "", None).map(|s| Some(s.trim().to_owned()))
}

/// `now` with each of `texts` taken out once, None where one is not in it.
fn without(now: &str, texts: &[String]) -> Option<String> {
    texts.iter().try_fold(now.to_owned(), |left, t| {
        let at = left.find(t.as_str())?;
        Some(format!("{}{}", &left[..at], &left[at + t.len()..]))
    })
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
