// The lock on commits made in one tree. `make file-staged` holds it for its whole run, and the other commits made in the same tree -
// `make tick`'s filing, the ledger's owed rows ([`super::ledger_passes`]) and the tier review's carried filings - wait on it before
// they read HEAD and swap it. Without it two writers interleave, one commits on a merge the other then abandons, and their commits end
// on no ref.
//
// The lock is in the tree's own git directory, so one worktree's filing never waits on another's commit. It is an `flock`, which ends
// with the process that holds it, and the holder writes its line into the file, so that a writer that waits past [`WAIT`] can name it.

use std::fs::File;
use std::io::Write as _;
use std::path::{Path, PathBuf};

// The lock file's name in the tree's own git directory.
pub const NAME: &str = "l7r-clone-commit.lock";

// How long a writer waits on the lock, in seconds: a filing that merges, and that checks what a feature it closes still owes, runs for
// tens of seconds.
// PROCESS: COMMITS_TAKE_TURNS_IN_A_TREE.wait_bounded
pub const WAIT: f64 = 300.0;

// PROCESS: COMMITS_TAKE_TURNS_IN_A_TREE.lock_per_tree
// The lock of the tree at `tree`: [`NAME`] in its own git directory.
//
// # Errors
//
// `tree` is in no repository.
pub fn path(tree: &Path) -> Result<PathBuf, String> {
    let top =
        super::top_of(tree).ok_or_else(|| format!("{} is in no repository", tree.display()))?;
    Ok(l7r_base::layout::own_git_dir(&top).join(NAME))
}

// The tree's commit lock, held until dropped.
#[must_use = "the lock is let go when this is dropped"]
#[derive(Debug)]
pub struct Held(File);

impl Drop for Held {
    fn drop(&mut self) {
        // let go by `flock -u` and not by the close alone: a child that another thread forked before its exec holds a copy of the
        // descriptor for a moment, and the lock would stay held through it
        let _ = l7r_base::tool::flock(&self.0, "-u");
    }
}

// PROCESS: COMMITS_TAKE_TURNS_IN_A_TREE.one_committer_at_a_time, COMMITS_TAKE_TURNS_IN_A_TREE.wait_bounded
// The tree's commit lock taken for `who` (the holder's line written into it), waiting `wait` seconds at most: [`Held`], which holds
// it until it is dropped.
//
// # Errors
//
// `tree` is in no repository, the lock file cannot be opened, or `wait` passed with another writer holding it - that writer named.
pub fn held(tree: &Path, who: &str, wait: f64) -> Result<Held, String> {
    let lock = path(tree)?;
    let taken = l7r_base::tool::flock_within(&lock, wait)
        .map_err(|e| format!("{}: {e}", lock.display()))?;
    let Some(mut file) = taken else {
        let holder = std::fs::read_to_string(&lock).unwrap_or_default();
        return Err(format!(
            "the tree's commit lock {} is held past {wait} s by {} - a filing or a tier-cycle commit in this tree; run this again once it ends (477 T211)",
            lock.display(),
            holder.trim()
        ));
    };
    // the holder's line, for a writer that waits past its bound; a write that fails leaves the lock held all the same
    let _ = file
        .set_len(0)
        .and_then(|()| writeln!(file, "{who} (pid {})", std::process::id()));
    Ok(Held(file))
}

#[cfg(test)]
mod tests;
