//! 463 T007 (unit G5), 476 T07: the common directory and a feature's log in the develop branch layout.

use super::none;
use crate::guards::event_log_hooks::{common_git_dir, log_path_in};

// GUARD_EDIT_OK: feature 476 T07 - step 11 unit R-G5: the layout case built in the develop branch layout alone
/// 463 T007 (unit G5, FR-008), 476 T07: the common directory and the log a line is filed in, from the layout resolver - the
/// checkout's `.git` from the checkout and from every tree under its `.worktrees/` (the coordinator's registered) - and a tree with
/// no `.git` of its own keeps its `.git`, never walked up.
#[test]
fn the_common_dir_and_the_log_resolve_from_every_tree() {
    let m = crate::checks::testkit::new_layout("guard-events-layout", true);
    let common = m.join(".git");
    for tree in [
        m.to_path_buf(),
        m.join(".worktrees/coordinator"),
        m.join(".worktrees/b1"),
    ] {
        assert_eq!(common_git_dir(&tree), common, "{tree:?}");
        assert_eq!(
            log_path_in(&tree, "463-x", &none),
            common.join("l7r-events/463-x.jsonl")
        );
        assert_eq!(
            log_path_in(&tree, "", &none),
            common.join("l7r-events/_unassigned.jsonl")
        );
    }
    let bare = m.join(".worktrees/none");
    std::fs::create_dir_all(&bare).unwrap();
    assert_eq!(common_git_dir(&bare), bare.join(".git"));
}
