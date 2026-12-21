// THE ONE CONTENT TEST KEPT END TO END (491 T20): [`content`] reads HEAD's tree from git - git's own work, which no value stands in
// for; what is made of its reading is [`super::super::content_of`]'s, tested beside it on values.

use l7r_gate_core::ci::fixtures::{git, repo, scratch};

use super::super::content;

#[test]
fn content_is_none_outside_a_repository_and_head_s_tree_in_one() {
    let bare = scratch("lane-repeat-content-bare");
    assert_eq!(content(bare.path()), "");
    let dir = repo("lane-repeat-content");
    let at = dir.path();
    assert_eq!(content(at), git(at, &["rev-parse", "HEAD^{tree}"]));
}
