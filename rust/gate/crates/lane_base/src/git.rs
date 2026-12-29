// `git` asked of a tree, and the clone a directory belongs to.

use std::path::{Path, PathBuf};
use std::process::Command;

// The absolute git common directory of the clone `cwd` belongs to, shared by its pool trees and the lane's tree. `Ok(None)` only
// on git's own word that `cwd` is in no repository, and an error where git could not say: read as no repository, a git failing
// under load would make the lane's verbs do nothing and let a landing by hand run with no hold.
//
// # Errors
//
// Git gave no answer within [`crate::clone_of::WAIT_S`]: what it last said.
pub fn common_dir(cwd: &Path) -> Result<Option<PathBuf>, String> {
    crate::clone_of::of(cwd)
}

// `git -C cwd args`'s stdout, where it succeeded.
#[must_use]
pub fn git(cwd: &Path, args: &[&str]) -> Option<String> {
    let done = karo_gate_core::spawn::output(Command::new("git").arg("-C").arg(cwd).args(args));
    done.ok()
        .filter(|o| o.status.success())
        .map(|o| String::from_utf8_lossy(&o.stdout).into_owned())
}

// Whether `tip` lacks `commit`, on git's own word: false where git gave no answer, as for a commit it does not know, so that a git that
// failed is never read as a commit that is missing.
#[must_use]
pub fn lacks(cwd: &Path, tip: &str, commit: &str) -> bool {
    let ask = ["merge-base", "--is-ancestor", commit, tip];
    let done = karo_gate_core::spawn::output(Command::new("git").arg("-C").arg(cwd).args(ask));
    done.is_ok_and(|o| o.status.code() == Some(1))
}

// The tree whose task files say what the pool of builders has to do: the coordinator's. Never the common directory's parent, the
// main checkout, whose `tasks.md` files lag behind the coordinator's filings.
#[must_use]
pub fn pool_tree(common: &Path) -> std::path::PathBuf {
    karo_text::layout::Layout::from_common(common).coordinator()
}

#[cfg(test)]
mod tests;
