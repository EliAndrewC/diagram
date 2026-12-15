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
//!
//! AND WHAT ITS ARCHIVE STEP MOVED (484 T62; lane-345's tier review, finding f417): a filing's first step is the tick's archive
//! (484 T59), which takes ticked boxes out of tasks.md into tasks-done.md and may fold records into `archive/` parts, removing a flat
//! one. Each record it changed is named with its whole text before and after the step ([`Wrote::moved`]), and laid onto HEAD's text
//! first the same way (before -> after; a record it removed taken out of the commit), the filings' own texts then laid on that.

use std::path::{Path, PathBuf};

use l7r_gate_task::task_add::wrote::Moved;
use std::process::{Command, Stdio};

/// A record's changes by its archive step, in the order made: each one's text before and after it, None where no file.
type Changes = Vec<(Option<String>, Option<String>)>;

/// The text the carry's filings wrote, by file: its path from the tree's top and each text a filing put into it; and why a filing's
/// file could not be placed under the tree's top, which [`commit`] refuses.
#[derive(Default)]
pub(super) struct Wrote {
    files: Vec<(String, Vec<String>)>,
    /// each record an archive step changed, from the tree's top, with each change's text before and after it, in the order made
    moves: Vec<(String, Changes)>,
    astray: Vec<String>,
}

impl Wrote {
    /// `text`, which a filing put into the file at `path` under `tree`; where the tree is in no repository or the path is outside
    /// its top, why, in place of the file.
    pub(super) fn add(&mut self, tree: &Path, path: &Path, text: String) {
        let Some(rel) = self.placed(tree, path) else {
            return;
        };
        match self.files.iter_mut().find(|(r, _)| *r == rel) {
            Some((_, texts)) => texts.push(text),
            None => self.files.push((rel, vec![text])),
        }
    }

    /// A record a filing's archive step changed (484 T62), placed under `tree`'s top as [`Wrote::add`] places a text.
    pub(super) fn moved(&mut self, tree: &Path, m: Moved) {
        let Some(rel) = self.placed(tree, &m.path) else {
            return;
        };
        match self.moves.iter_mut().find(|(r, _)| *r == rel) {
            Some((_, changes)) => changes.push((m.before, m.after)),
            None => self.moves.push((rel, vec![(m.before, m.after)])),
        }
    }

    /// `path` from the top of `tree`'s repository; None where the tree is in none or the path is outside its top, why kept.
    fn placed(&mut self, tree: &Path, path: &Path) -> Option<String> {
        // a record the step removed is placed by its directory, which stands (a fold removes the flat file alone)
        let at = |p: &Path| {
            p.canonicalize()
                .or_else(|e| match (p.parent(), p.file_name()) {
                    (Some(d), Some(f)) => d.canonicalize().map(|d| d.join(f)),
                    _ => Err(e),
                })
                .unwrap_or_else(|_| p.to_path_buf())
        };
        let rel = top(tree).and_then(|top| {
            at(path)
                .strip_prefix(at(&top))
                .ok()
                .map(|r| r.to_string_lossy().into_owned())
        });
        if rel.is_none() {
            self.astray.push(format!(
                "{} is not under the top of {}'s repository",
                path.display(),
                tree.display()
            ));
        }
        rel
    }

    /// Whether the index's entry `staged` (a blob id, "" for none) at `rel` is a text the filing's own archive or roll-over step
    /// left there (477 T575): any of its changes' after-texts, a removal standing for no entry.
    fn staged_by_step(&self, top: &Path, rel: &str, staged: &str) -> bool {
        let changes = self.moves.iter().filter(|(r, _)| r == rel);
        changes.flat_map(|(_, c)| c).any(|(_, after)| {
            after
                .as_deref()
                .map_or_else(String::new, |text| {
                    git(top, &["hash-object", "--stdin"], text, None).unwrap_or_default()
                })
                .trim()
                == staged
        })
    }

    /// Every path written, moves first, each once.
    fn paths(&self) -> Vec<&str> {
        let mut paths: Vec<&str> = Vec::new();
        for rel in self
            .moves
            .iter()
            .map(|(r, _)| r)
            .chain(self.files.iter().map(|(r, _)| r))
        {
            if !paths.contains(&rel.as_str()) {
                paths.push(rel);
            }
        }
        paths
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
    if wrote.files.is_empty() && wrote.moves.is_empty() {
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
    for rel in wrote.paths() {
        let mut text = git(&top, &["show", &format!("{head}:{rel}")], "", None).unwrap_or_default();
        let mut gone = false;
        // 484 T62: the archive step's changes first, in the order made, each its before -> after laid on HEAD's text
        let moves = wrote.moves.iter().filter(|(r, _)| r == rel);
        for (before, after) in moves.flat_map(|(_, changes)| changes) {
            let (base, changed) = (
                before.as_deref().unwrap_or(""),
                after.as_deref().unwrap_or(""),
            );
            text = merged(&gitdir, &text, base, changed).map_err(|why| format!("{rel}: {why}"))?;
            gone = after.is_none();
        }
        if let Some((_, texts)) = wrote.files.iter().find(|(r, _)| r == rel) {
            let now = std::fs::read_to_string(top.join(rel)).unwrap_or_default();
            // the file now less the carry's own text: another writer's edits, made before or while it filed, are on both sides
            let was = without(&now, texts).ok_or_else(|| format!("{rel}: the carry's lines are no longer in it as written - another writer edited them"))?;
            text = merged(&gitdir, &text, &was, &now).map_err(|why| format!("{rel}: {why}"))?;
            gone = false;
        }
        // a record the step removed (a flat tail folded into parts) is taken out of the commit, not committed empty
        let blob = (!gone)
            .then(|| git(&top, &["hash-object", "-w", "--stdin"], &text, None))
            .transpose()?
            .map(|b| b.trim().to_owned());
        blobs.push((rel, blob));
    }
    let made = on_head(&top, &gitdir, &head, &blobs, message)?;
    let made = made.trim();
    // the shared index follows where it held HEAD's text, or a text the filing's own step staged (477 T575: the roll-over's
    // `write_room` stages plan.md before the stub goes in, and the index was left there, holding the next `make file-staged`); one
    // staged by another writer stays theirs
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
        let follow = entry(rel, blob.as_deref());
        let follow: Vec<&str> = follow.iter().map(String::as_str).collect();
        (staged.trim() == was.trim() || wrote.staged_by_step(&top, rel, staged.trim()))
            .then(|| git(&top, &follow, "", None))
            .transpose()?;
    }
    drop(lock);
    git(&top, &["rev-parse", "--short", made], "", None).map(|s| Some(s.trim().to_owned()))
}

/// The `git update-index` that puts `blob` at `rel`, or where it is None takes `rel` out (484 T62: a record the archive removed).
fn entry(rel: &str, blob: Option<&str>) -> Vec<String> {
    match blob {
        Some(blob) => [
            "update-index",
            "--add",
            "--cacheinfo",
            &format!("100644,{blob},{rel}"),
        ]
        .map(str::to_owned)
        .to_vec(),
        None => ["update-index", "--force-remove", "--", rel]
            .map(str::to_owned)
            .to_vec(),
    }
}

/// `now` with each of `texts` taken out once, None where one is not in it.
fn without(now: &str, texts: &[String]) -> Option<String> {
    texts.iter().try_fold(now.to_owned(), |left, t| {
        let at = left.find(t.as_str())?;
        Some(format!("{}{}", &left[..at], &left[at + t.len()..]))
    })
}

/// `blobs` (each path and its blob, None for a path taken out) committed on `head` through a private index, and HEAD moved there from `head` alone (a
/// compare-and-swap): the commit.
fn on_head(
    top: &Path,
    gitdir: &Path,
    head: &str,
    blobs: &[(&str, Option<String>)],
    message: &str,
) -> Result<String, String> {
    let index = gitdir.join(format!("l7r-carry-{}.index", std::process::id()));
    let built = git(top, &["read-tree", head], "", Some(&index)).and_then(|_| {
        for (rel, blob) in blobs {
            let put = entry(rel, blob.as_deref());
            let put: Vec<&str> = put.iter().map(String::as_str).collect();
            git(top, &put, "", Some(&index))?;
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
