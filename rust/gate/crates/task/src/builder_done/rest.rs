//! AN INTEGRATE REPAIR'S REST (461 T102): where a change before the last stops its handout in conflict, the changes after it are
//! not applied - `git cherry-pick -n` picks nothing over unmerged paths - but named, one command a line in the tree's git
//! directory, for the builder to run in order once the conflict is resolved and added, each `--stacked` over what the earlier left
//! staged. The block names the file (`make builder-brief`'s repair line); every handout that builds clears it first, so a stale one
//! never names another repair's changes.

use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use l7r_shared::builder_queue::repairs;

use crate::builder_tree;

/// The file's name in the tree's git directory.
const REST: &str = "l7r-rest";

/// Where `tree`'s rest is written.
pub(crate) fn path(tree: &Path) -> PathBuf {
    builder_tree::tree_git_dir(tree).join(REST)
}

/// `tree`'s rest removed, where one stands.
pub(super) fn clear(tree: &Path) {
    let _ = std::fs::remove_file(path(tree));
}

/// The `rest` of `shas` written for `tree`, one `make carry-stacked` line a change (`repairs::rest_line`: the no-commit carry's
/// door, stacked, through make - the binary's own line is refused by the make-only guard); what to say of it.
pub(super) fn write(tree: &Path, rest: &[String]) -> String {
    let lines = rest.iter().fold(String::new(), |mut all, sha| {
        let _ = writeln!(all, "{}", repairs::rest_line(sha));
        all
    });
    let at = path(tree);
    let _ = std::fs::write(&at, lines);
    let short: Vec<&str> = rest.iter().map(|s| s.get(..10).unwrap_or(s)).collect();
    let mut said = String::new();
    let _ = writeln!(said, "builder-tree: not applied yet, to apply stacked once the conflict is resolved and added: {} ({}) - one line a change, run in the tree in order", at.display(), short.join(" "));
    said
}
