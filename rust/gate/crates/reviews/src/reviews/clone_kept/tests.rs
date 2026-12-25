use super::{every, keep, let_go, stands, PREFIX};
use crate::reviews::tests::{bare, dir, gits};

// A commit kept outlives the checkout that takes its tree off it, until it is let go. A repository with no `staging` keeps none, and
// neither does a revision that names no commit.
// Asserts COMMITS_TAKE_TURNS_IN_A_TREE.tool_commit_kept.
#[test]
fn a_commit_is_kept_by_ref_until_it_is_let_go() {
    let d = bare("clone-kept");
    gits(&d, "git init -q && git commit -q --allow-empty -m base");
    assert_eq!(keep(&d, "HEAD"), None);
    gits(&d, "git update-ref refs/heads/staging HEAD");
    gits(&d, "git checkout -q --detach");
    gits(&d, "git commit -q --allow-empty -m ruling");
    let name = keep(&d, "HEAD").unwrap();
    gits(&d, "git checkout -q --detach refs/heads/staging");
    let sha = name.strip_prefix(PREFIX).unwrap();
    assert!(stands(&d, &name));
    assert_eq!(every(&d), [sha]);
    assert_eq!(keep(&d, "no-such-commit"), None);
    let_go(&d, sha);
    assert!(!stands(&d, &name) && every(&d).is_empty());
}

// Asserts COMMITS_TAKE_TURNS_IN_A_TREE.tool_commit_kept.
#[test]
fn outside_a_repository_nothing_is_kept() {
    let d = dir("clone-kept-none");
    assert!(keep(&d, "HEAD").is_none() && every(&d).is_empty());
}
