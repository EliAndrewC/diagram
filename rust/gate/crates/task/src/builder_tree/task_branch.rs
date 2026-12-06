//! THE HANDOUT'S TASK BRANCH (463 T158, step 9's unit B1; D5): at the knob `hand-in-ref` `branch` (`l7r_shared::tiers`), a handout
//! ends, whatever its route (warm, cold, at staging's tip), with its tree checked out on `task/<feature>-<T1>[+<T2>...]`
//! (`task_refs::branch_of`) at the base it stands at ([`made`]); `make builder-done` keeps the hand-in's commit on that branch in
//! place of the done refs (`builder_done`'s `kept_in`); and a release detaches a tree left on a task branch ([`detached`]), so no
//! free tree stands on a branch the carry deletes (the drafter's choice, the plan silent). At `done-ref`, the default, nothing of
//! this runs: the tree stays detached and the commit is kept under its done refs.

use std::path::Path;

use l7r_shared::builder_queue::task_refs;

use super::{git, tree_git_dir};

/// `tree`, handed out to `feature`'s `tasks`, checked out on its task branch at its HEAD where the knob reads `branch`: the
/// handout's line saying so, that the branch keeps a commit its base lacks and the tree is left detached, or that git could not
/// (the tree then stands detached, and its hand-in still keeps its commit on the branch); "" at `done-ref`. The branch is made where
/// none stands and moved (`-B`) only where the base holds its commit - a carried one, or the base itself - so nothing is lost: a
/// branch these tasks left from an earlier handout at a commit the base lacks keeps it, applied to the tree uncommitted by
/// `build_on`, until this hold's hand-in replaces it, as a done ref is (461 T09). WHY (463 T162, the tier review's f246): `-B`
/// alone moved such a branch back to the base, its uncarried commit then on no ref. The knob is read from the clone whose git common
/// directory is `common`; public so the lane's end-to-end world runs this step of its handout stand-in (463 T163).
#[must_use]
pub fn made(common: &Path, tree: &Path, tasks: &[String], feature: &str) -> String {
    if !l7r_shared::tiers::hand_in_branch(common) {
        return String::new();
    }
    let names: Vec<&str> = tasks.iter().map(String::as_str).collect();
    let branch = task_refs::branch_of(feature, &names);
    let at = tree.display();
    let full = format!("refs/heads/{branch}");
    let stands = git(tree, &["rev-parse", "-q", "--verify", &full]).0 == Some(0);
    if stands && git(tree, &["merge-base", "--is-ancestor", &full, "HEAD"]).0 != Some(0) {
        return format!("builder-tree: {at} is left detached: {branch} keeps a commit its base lacks, built on here uncommitted, until this hold's hand-in replaces it (hand-in-ref branch, 463 T162)\n");
    }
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

/// `feature`'s `tasks`' task branch deleted, in `clone`, where it still stands at the base the registry records for `tree`'s hold
/// (`builder_pool::started`, read while the hold is still on the entry): a branch that holds no commit of its own past its start is
/// no hand-in, and left standing the next handout of those tasks reads it as one. A branch a hand-in moved, or no recorded start, is
/// left; `update-ref -d <ref> <base>` deletes only while it is still that commit. WHY (477 T13): on 2026-12-06 `make builder-brief
/// T=T11,T12 F=477` refused with `git cherry-pick -n ... 74970b15a7 is a merge but no -m option was given` - released holds had left
/// both tasks' branches at their start, a staging merge, which the handout tried to carry. Run after [`detached`], so the tree no
/// longer stands on it.
pub(super) fn dropped(common: &Path, clone: &Path, tree: &Path, tasks: &[String], feature: &str) {
    let Some(at) = l7r_shared::builder_pool::started(common, tree) else {
        return;
    };
    let names: Vec<&str> = tasks.iter().map(String::as_str).collect();
    let full = format!("refs/heads/{}", task_refs::branch_of(feature, &names));
    git(clone, &["update-ref", "-d", &full, &at.base]);
}
