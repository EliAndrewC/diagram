use super::*;

use crate::ci::fixtures;

#[test]
fn the_coordinator_s_tree_is_a_worktree_kept_out_of_status_and_named_once() {
    let dir = fixtures::repo("layout-world");
    let common = dir.join(".git");
    // named elsewhere first: the second naming drops it, one coordinator entry left
    name_coordinator(&common, &dir.join("one"));
    let tree = coordinator_tree(&dir);
    let named = builder_pool::read_all(&common);
    assert_eq!(
        named.iter().map(|t| t.tree.clone()).collect::<Vec<_>>(),
        [tree.clone()]
    );
    assert_eq!(fixtures::git(&dir, &["status", "--porcelain"]), "");
    // made again, the ignore line stands once
    fixtures::git(
        &dir,
        &["worktree", "remove", "--force", &tree.to_string_lossy()],
    );
    coordinator_tree(&dir);
    let exclude = std::fs::read_to_string(common.join("info/exclude")).unwrap();
    assert_eq!(exclude.matches("/.worktrees/").count(), 1);
}

#[test]
fn a_stray_clone_is_a_repository_holding_the_log_it_was_given() {
    let dir = fixtures::scratch("layout-world-stray");
    let clones = stray_clone(&dir, "a.jsonl", "{}\n");
    let git = clones.join("old/.git");
    assert_eq!(
        std::fs::read_to_string(git.join("l7r-events/a.jsonl")).unwrap(),
        "{}\n"
    );
    assert!(git.join("task-starts.jsonl").is_file() && git.join("HEAD").is_file());
}
