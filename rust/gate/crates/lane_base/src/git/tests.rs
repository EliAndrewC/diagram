// `git` asked of a tree, and the tree the pool of builders is read from.

use l7r_gate_core::ci::{fixtures::repo, layout_world::coordinator_of};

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
