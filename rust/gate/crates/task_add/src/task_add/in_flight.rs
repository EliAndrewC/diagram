// A FILING IN FLIGHT IN A BUILDER'S TREE. A hand-in commits its tree whole, so a `make task-add` still running in the background there
// would have its half-checked file swept into the task's commit, and could not take it back out if its own checks then failed. A hand-in
// carries the task's work and the filings that ENDED in its tree, never one still being written.
//
// So the two share one lock of the tree (`l7r-filing.lock` in the tree's own git directory), held by the hand-in for its whole run and
// by a filing from before it writes until what it wrote is kept or gone. The later of the two waits, and a filing that waited out a
// hand-in finds its tree released and files itself onto `staging` ([`super::released`]).

use std::path::{Path, PathBuf};

// The per-tree lock a filing's writes and a hand-in's run share.
const LOCK: &str = "l7r-filing.lock";
// How long either waits for the other's hold of [`LOCK`], in seconds (GUESS, a knob, unmeasured). The longest hold is a hand-in's whole
// run, which is seconds at `hand-in-base` `staged` and takes in the landing's first pass at `origin`.
const WAIT_S: f64 = 900.0;

// The tree's own git directory, none outside git.
fn git_dir(tree: &Path) -> Option<PathBuf> {
    let (code, out) = crate::git(tree, &["rev-parse", "--absolute-git-dir"]);
    let text = String::from_utf8_lossy(&out).trim().to_owned();
    (code == Some(0) && !text.is_empty()).then(|| PathBuf::from(text))
}

// The tree's lock held, none outside git.
//
// # Errors
// The lock not had in [`WAIT_S`].
pub fn hold(tree: &Path) -> Result<Option<std::fs::File>, String> {
    let Some(dir) = git_dir(tree) else {
        return Ok(None);
    };
    let path = dir.join(LOCK);
    let held = l7r_os::tool::flock_within(&path, WAIT_S)
        .map_err(|e| format!("{}: {e}", path.display()))?;
    // made whether or not it is needed: a test that had to reach it would wait out the whole of [`WAIT_S`]
    let still = format!("{} is still held after {WAIT_S} s: a make task-add or a make builder-done in this tree has not ended (its process: fuser -v {})", path.display(), path.display());
    held.map(Some).ok_or(still)
}

#[cfg(test)]
mod tests;
