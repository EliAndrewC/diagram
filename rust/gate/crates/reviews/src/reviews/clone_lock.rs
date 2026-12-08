//! THE CLONE'S COMMIT LOCK (477 T211): `make file-staged` holds it for its whole run (`land`'s `file_staged`), and the tier-cycle's
//! own commits in the same tree - ledger-owed's rows (467 T42, [`super::ledger_passes`]) and the tier review's carried filings (468
//! T117, `lane`'s `review/own.rs`) - wait on it before they read HEAD and swap it. WHY: on 2026-12-08 (the coordinator's reflog,
//! 13:18:36-13:19:41) the session's filing merged in the clone itself while ledger-owed committed 27c441fab1 on that merge, and the
//! tier-cycle's filing that followed stopped at `staging`'s tip and could not go back: 033bea7298 and 27c441fab1 were left on no ref.
//! The lock is the tree's own (its git directory, so one worktree's filing never waits on another's commit), an `flock` that ends
//! with the process holding it; the holder's line is written into it, so a writer that waits past [`WAIT`] names who holds it.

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

/// The tree's commit lock taken for `who` (the holder's line written into it), waiting `wait` seconds at most: the open file, which
/// holds it until it is dropped.
///
/// # Errors
///
/// `tree` is in no repository, the lock file cannot be opened, or `wait` passed with another writer holding it - that writer named.
pub fn held(tree: &Path, who: &str, wait: f64) -> Result<File, String> {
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
    Ok(file)
}

#[cfg(test)]
mod tests;
