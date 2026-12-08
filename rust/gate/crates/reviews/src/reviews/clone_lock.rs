//! THE CLONE'S COMMIT LOCK (477 T211): `make file-staged` holds it for its whole run (`land`'s `file_staged`), and the tier-cycle's
//! own commits in the same tree - ledger-owed's rows (467 T42, [`super::ledger_passes`]) and the tier review's carried filings (468
//! T117, `lane`'s `review/own.rs`) - wait on it before they read HEAD and swap it. WHY: on 2026-12-08 (the coordinator's reflog,
//! 13:18:36-13:19:41) the session's filing merged in the clone itself while ledger-owed committed 27c441fab1 on that merge, and the
//! tier-cycle's filing that followed stopped at `staging`'s tip and could not go back: 033bea7298 and 27c441fab1 were left on no ref.
//! The lock is the tree's own (its git directory, so one worktree's filing never waits on another's commit), an `flock` that ends
//! with the process holding it; the holder's line is written into it, so a writer that waits past [`WAIT`] names who holds it. It is
//! let go by `flock -u` when its [`Held`] is dropped, not by the close alone (477 T228): a child another thread forked before its exec
//! holds a copy of the descriptor a moment, and the lock stayed held through it (f79d35b7cd's "held past 0 s", passing on rerun).

use std::fs::File;
use std::io::Write as _;
use std::path::{Path, PathBuf};

/// The lock file's name in the tree's own git directory.
pub const NAME: &str = "l7r-clone-commit.lock";

/// How long a writer waits on the lock, in seconds: a filing that merges and checks its closing runs for tens of seconds.
/// PROCESS: GUESS (no ident stands yet; a knob, never a target).
pub const WAIT: f64 = 300.0;

/// The lock of the tree at `tree`: [`NAME`] in its own git directory.
///
/// # Errors
///
/// `tree` is in no repository.
pub fn path(tree: &Path) -> Result<PathBuf, String> {
    let out = l7r_gate_core::spawn::output(
        std::process::Command::new("git")
            .arg("-C")
            .arg(tree)
            .args(["rev-parse", "--absolute-git-dir"]),
    )
    .ok()
    .filter(|o| o.status.success())
    .ok_or_else(|| format!("{} is in no repository", tree.display()))?;
    Ok(PathBuf::from(String::from_utf8_lossy(&out.stdout).trim()).join(NAME))
}

/// The tree's commit lock, held until dropped: the open lock file, let go by `flock -u` (477 T228), as the registry's turn is (`task`'s
/// `builder_tree/turn.rs`, 477 T199).
#[must_use = "the lock is let go when this is dropped"]
#[derive(Debug)]
pub struct Held(File);

impl Drop for Held {
    fn drop(&mut self) {
        // let go by `flock -u`, not by the close alone: a child another thread forked before its exec holds a copy a moment
        let _ = l7r_shared::tool::flock(&self.0, "-u");
    }
}

/// The tree's commit lock taken for `who` (the holder's line written into it), waiting `wait` seconds at most: [`Held`], which holds
/// it until it is dropped.
///
/// # Errors
///
/// `tree` is in no repository, the lock file cannot be opened, or `wait` passed with another writer holding it - that writer named.
pub fn held(tree: &Path, who: &str, wait: f64) -> Result<Held, String> {
    let lock = path(tree)?;
    let taken = l7r_shared::tool::flock_within(&lock, wait)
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
