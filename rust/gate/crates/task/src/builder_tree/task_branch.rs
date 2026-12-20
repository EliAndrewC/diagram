// THE HANDOUT'S TASK BRANCH (463 T158, step 9's unit B1; D5): at the knob `hand-in-ref` `branch` (`l7r_lane::tiers`), a handout
// ends, whatever its route (warm, cold, at staging's tip), with its tree checked out on `task/<feature>-<T1>[+<T2>...]`
// (`task_refs::branch_of`) at the base it stands at ([`made`]); `make builder-done` keeps the hand-in's commit on that branch in
// place of the done refs (`builder_done`'s `kept_in`); and a release detaches a tree left on a task branch ([`detached`]), so no
// free tree stands on a branch the carry deletes (the drafter's choice, the plan silent). At `done-ref`, the default, nothing of
// this runs: the tree stays detached and the commit is kept under its done refs.

use std::path::Path;

use super::{git, tree_git_dir};

// `tree`, handed out to `feature`'s `tasks`, checked out on its task branch at its HEAD where the knob reads `branch`: the
// handout's line saying so, that the branch keeps a commit its base lacks and the tree is left detached, or that git could not
// (the tree then stands detached, and its hand-in still keeps its commit on the branch); "" at `done-ref`. The branch is made where
// none stands and moved (`-B`) only where the base holds its commit - a carried one, or the base itself - so nothing is lost: a
// branch these tasks left from an earlier handout at a commit the base lacks keeps it, applied to the tree uncommitted by
// `build_on`, until this hold's hand-in replaces it, as a done ref is (461 T09). WHY (463 T162, the tier review's f246): `-B`
// alone moved such a branch back to the base, its uncarried commit then on no ref. The knob is read from the clone whose git common
// directory is `common`; public so the lane's end-to-end world runs this step of its handout stand-in (463 T163).
//
// A BATCH'S FIX-UP (`at`, its batch's ref `refs/l7r/batch/<id>`) stands on `task/<repair>` ([`of_fixup`]), never on its tasks'
// names. WHY (477 T513): lane-468's r512 held 43 tasks, `task/477-T468+485-T20+...+T511`, a name whose ref lock git could not
// write past the file system's 255 bytes; its hand-in moves the batch's ref, never this branch, so the name keeps nothing.
#[must_use]
pub fn made(
    common: &Path,
    tree: &Path,
    tasks: &[String],
    feature: &str,
    at: Option<&str>,
) -> String {
    if !l7r_lane::tiers::hand_in_branch(common) {
        return String::new();
    }
    let names: Vec<&str> = tasks.iter().map(String::as_str).collect();
    let branch = at
        .and_then(|r| of_fixup(common, r))
        .unwrap_or_else(|| l7r_base::names::branch_of(feature, &names));
    let at = tree.display();
    let full = format!("refs/heads/{branch}");
    let stands = git(tree, &["rev-parse", "-q", "--verify", &full]).0 == Some(0);
    if stands && git(tree, &["merge-base", "--is-ancestor", &full, "HEAD"]).0 != Some(0) {
        return format!("builder-tree: {at} is left detached: {branch} keeps a commit its base lacks, built on here uncommitted, until this hold's hand-in replaces it (hand-in-ref branch, 463 T162)\n");
    }
    // `-b` where none was read: git then refuses a branch that does stand (494 T81)
    let make = if stands { "-B" } else { "-b" };
    if git(tree, &["checkout", "-q", make, &branch]).0 == Some(0) {
        format!("builder-tree: {at} stands on its task branch {branch} (hand-in-ref branch, 463 T158)\n")
    } else {
        format!("builder-tree: {at} could NOT be checked out on its task branch {branch} (git checkout {make} failed): it stands detached, and its hand-in keeps its commit on the branch all the same\n")
    }
}

// The task branch a fix-up handout at `at` stands on, `task/<repair>` - the open fix-up entry whose ref `at` is, else the batch's
// id the ref names (`task/<batch>`, as `prewarm::kept_by` names its log) - or none where `at` is no batch's ref (477 T513).
fn of_fixup(common: &Path, at: &str) -> Option<String> {
    let batch = at.strip_prefix(super::start::BATCH)?;
    let id = l7r_queue::builder_queue::repairs::open(common)
        .into_iter()
        .find(|r| r.at == at)
        .map_or_else(|| batch.replace('/', "-"), |r| r.id);
    Some(format!("task/{id}"))
}

// `tree` detached where it stands, its work kept, where its HEAD names a task branch - whatever the knob reads, so a branch in
// flight when it was set back to `done-ref` is left by its tree too: that branch's full name, which [`dropped`] drops (477 T513:
// a fix-up's is named by its repair, not its tasks). Its HEAD is read from the tree's own git directory: a release at `done-ref`
// starts no git for it.
pub(super) fn detached(tree: &Path) -> Option<String> {
    let head = tree_git_dir(tree)
        .ok()
        .and_then(|dir| std::fs::read_to_string(dir.join("HEAD")).ok())
        .unwrap_or_default();
    let on = head
        .trim()
        .strip_prefix("ref: ")
        .filter(|r| r.starts_with(l7r_lane::task_refs::TASK_BRANCHES))?
        .to_owned();
    git(tree, &["checkout", "-q", "--detach"]);
    Some(on)
}

// `feature`'s `tasks`' task branch deleted, in `clone`, where it still stands at the base the registry records for `tree`'s hold
// (`builder_pool::started`, read while the hold is still on the entry): a branch that holds no commit of its own past its start is
// no hand-in, and left standing the next handout of those tasks reads it as one. A branch a hand-in moved, or no recorded start, is
// left; `update-ref -d <ref> <base>` deletes only while it is still that commit. WHY (477 T13): on 2026-12-06 `make builder-brief
// T=T11,T12 F=477` refused with `git cherry-pick -n ... 74970b15a7 is a merge but no -m option was given` - released holds had left
// both tasks' branches at their start, a staging merge, which the handout tried to carry. Run after [`detached`], so the tree no
// longer stands on it; `stood` the branch it detached the tree from, which names the branch where it did (477 T513).
pub(super) fn dropped(
    (common, clone): (&Path, &Path),
    tree: &Path,
    (tasks, feature): (&[String], &str),
    stood: Option<String>,
) {
    let Some(at) = l7r_base::builder_pool::started(common, tree) else {
        return;
    };
    let names: Vec<&str> = tasks.iter().map(String::as_str).collect();
    let full = stood
        .unwrap_or_else(|| format!("refs/heads/{}", l7r_base::names::branch_of(feature, &names)));
    git(clone, &["update-ref", "-d", &full, &at.base]);
}
