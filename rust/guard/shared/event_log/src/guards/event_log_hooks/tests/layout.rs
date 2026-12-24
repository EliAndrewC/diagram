use super::none;
use l7r_base::layout::common_git_dir;
use l7r_base::layout::log_path_in;

// The common directory, and the log that a line is filed in, are the checkout's `.git` from the checkout and from every tree under
// its `.worktrees/`. A directory with no `.git` of its own is not walked up from.
// Asserts HOOK_EVENTS_LOGGED.event_a_line.
#[test]
fn the_common_dir_and_the_log_resolve_from_every_tree() {
    let m = l7r_base::testkit::new_layout("guard-events-layout", true);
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
