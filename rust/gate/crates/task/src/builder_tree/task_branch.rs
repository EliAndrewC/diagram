//! THE HANDOUT'S TASK BRANCH (463 T158, step 9's unit B1; D5): at the knob `hand-in-ref` `branch` (`l7r_shared::tiers`), a handout
//! ends, whatever its route (warm, cold, at staging's tip), with its tree checked out on `task/<feature>-<T1>[+<T2>...]`
//! (`task_refs::branch_of`) at the base it stands at ([`made`]); `make builder-done` keeps the hand-in's commit on that branch in
//! place of the done refs (`builder_done`'s `kept_in`); and a release detaches a tree left on a task branch ([`detached`]), so no
//! free tree stands on a branch the carry deletes (the drafter's choice, the plan silent). At `done-ref`, the default, nothing of
//! this runs: the tree stays detached and the commit is kept under its done refs.

use std::path::Path;

use l7r_shared::builder_queue::task_refs;

use super::{git, tree_git_dir, Pool};

/// `tree`, handed out to `feature`'s `tasks`, checked out on its task branch at its HEAD where the knob reads `branch`: the
/// handout's line saying so, or that git could not (the tree then stands detached, and its hand-in still keeps its commit on the
/// branch); "" at `done-ref`. `-B`: a branch these tasks left from an earlier handout is reset to the new base - its commit, where
/// it waits, is applied to the tree uncommitted by `build_on` and superseded by this hold's hand-in, as a done ref is (461 T09).
pub(super) fn made(p: &Pool, tree: &Path, tasks: &[String], feature: &str) -> String {
    if !l7r_shared::tiers::hand_in_branch(&p.common) {
        return String::new();
    }
    let names: Vec<&str> = tasks.iter().map(String::as_str).collect();
    let branch = task_refs::branch_of(feature, &names);
    let at = tree.display();
    if git(tree, &["checkout", "-q", "-B", &branch]).0 == Some(0) {
        format!("builder-tree: {at} stands on its task branch {branch} (hand-in-ref branch, 463 T158)\n")
    } else {
        format!("builder-tree: {at} could NOT be checked out on its task branch {branch} (git checkout -B failed): it stands detached, and its hand-in keeps its commit on the branch all the same\n")
    }
}

/// `tree` detached where it stands, its work kept, where its HEAD names a task branch - whatever the knob reads, so a branch in
/// flight when it was set back to `done-ref` is left by its tree too. Its HEAD is read from the tree's own git directory: a
/// release at `done-ref` starts no git for it.
pub(super) fn detached(tree: &Path) {
    let head = tree_git_dir(tree)
        .ok()
        .and_then(|dir| std::fs::read_to_string(dir.join("HEAD")).ok())
        .unwrap_or_default();
    let on_branch = head
        .trim()
        .strip_prefix("ref: ")
        .is_some_and(|r| r.starts_with(task_refs::TASK_BRANCHES));
    if on_branch {
        git(tree, &["checkout", "-q", "--detach"]);
    }
}
