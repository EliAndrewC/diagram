// `git` asked of a tree, and the tree the pool of builders is read from.

use karo_gate_core::ci::{fixtures::repo, layout_world::coordinator_of};

use super::*;

#[test]
fn git_s_stdout_is_read_where_it_succeeded_and_the_clone_is_its_common_directory() {
    let dir = repo("lane-git");
    let common = dir.path().canonicalize().unwrap().join(".git");
    assert_eq!(git(&dir, &["log", "--format=%s"]).as_deref(), Some("c\n"));
    assert_eq!(git(&dir, &["rev-parse", "--verify", "-q", "nosuch"]), None);
    assert_eq!(common_dir(&dir).unwrap(), Some(common.clone()));
    let tree = coordinator_of(common.parent().unwrap());
    assert_eq!(pool_tree(&common), tree);
}

// Would catch a git that gave no answer read as its word that the commit is missing.
#[test]
fn a_commit_is_lacked_only_where_git_says_so() {
    let dir = repo("lane-git-lacks");
    let one = ["commit-tree", "HEAD^{tree}", "-p", "HEAD", "-m", "later"];
    let later = git(&dir, &one).unwrap();
    let later = later.trim();
    assert!(lacks(&dir, "HEAD", later));
    assert!(!lacks(&dir, later, "HEAD"));
    assert!(!lacks(&dir, "nosuch", later) && !lacks(&dir, "HEAD", "nosuch"));
    assert!(!lacks(Path::new("/nosuch"), "HEAD", later));
}
