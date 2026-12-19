// `git` asked of a tree, and the clone a directory belongs to (494 T35, moved down from `lane.rs`).

use std::path::{Path, PathBuf};
use std::process::Command;

// The absolute git common directory of the clone `cwd` belongs to, shared by its pool trees and the lane's tree: `Ok(None)` only on
// git's own word that `cwd` is in no repository. Why (462 T643): it read any failed git as no repository, so under load `make lane`,
// `lane-start`, `lane-release` and the hold's verbs said "is in no git repository" and did nothing, and a hand landing ran with no
// hold; it now asks as the hand-in's starts do (`runner::clone_of`, 462 T641), each start through the retried spawn (462 T638).
//
// # Errors
//
// Git gave no answer within `runner::clone_of::WAIT_S`: what it last said.
pub fn common_dir(cwd: &Path) -> Result<Option<PathBuf>, String> {
    crate::clone_of::of(cwd)
}

// `git -C cwd args`'s stdout, where it succeeded.
#[must_use]
pub fn git(cwd: &Path, args: &[&str]) -> Option<String> {
    let done = l7r_gate_core::spawn::output(Command::new("git").arg("-C").arg(cwd).args(args));
    done.ok()
        .filter(|o| o.status.success())
        .map(|o| String::from_utf8_lossy(&o.stdout).into_owned())
}

// The tree whose queue and pool the wait's "pool idle" reads (the tier review's f225): the coordinator's
// (`Layout::coordinator`), which the pool-idle Stop reads through the session's clone, as `dispatch::send` does - never the common
// directory's parent, the main checkout, whose `tasks.md` lags the coordinator's filings.
#[must_use]
pub fn pool_tree(common: &Path) -> std::path::PathBuf {
    l7r_shared::layout::Layout::from_common(common).coordinator()
}

#[cfg(test)]
mod tests;
