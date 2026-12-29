// Checks that [`content`] reads HEAD's tree from git, which no value can stand in for. What is made of that reading is tested on
// values, in `repeat/tests.rs`.

use karo_gate_core::ci::fixtures::{git, repo, scratch};

use super::super::content;

// Asserts EXPENSIVE_RUN_NOT_REPEATED.refused_batch_not_rerun.
#[test]
fn content_is_none_outside_a_repository_and_head_s_tree_in_one() {
    let bare = scratch("lane-repeat-content-bare");
    assert_eq!(content(bare.path()), "");
    let dir = repo("lane-repeat-content");
    let at = dir.path();
    assert_eq!(content(at), git(at, &["rev-parse", "HEAD^{tree}"]));
}
