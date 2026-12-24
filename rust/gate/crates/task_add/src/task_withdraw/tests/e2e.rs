// A withdrawal on the real `git`, whose own words are the thing said.

use crate::tests::{env_of, root_of};

// Where git fails, nothing is recorded in the event log, and that is said with git's words.
#[test]
fn a_withdrawal_where_git_fails_is_not_recorded_and_says_so() {
    // the real git, whose words are the thing said
    let dir = crate::tests::repo("withdraw-git-fails");
    let root = root_of(&dir);
    std::fs::write(root.join(".git/config"), "[[[bad\n").unwrap();
    let said = crate::task_withdraw::record(
        &root,
        "9001-x",
        &[("T01".to_owned(), "a duplicate".to_owned())],
        &env_of(&[]),
    );
    let words =
        said.starts_with("; not recorded in the event log - ") && said.contains("bad config");
    assert!(words, "{said}");
}
