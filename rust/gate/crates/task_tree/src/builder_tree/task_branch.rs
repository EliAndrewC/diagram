// The task branch a handout stands on.
//
// Where the knob `hand-in-ref` reads `branch` (`l7r_lane::tiers`), a handout ends with its tree checked out on its task branch,
// `task/<feature>-<T1>[+<T2>...]` or a fix-up's `task/<repair>`, at the base it stands at ([`made`], which says where the tree
// stays detached instead), and `make builder-done` keeps the hand-in's commit on that branch instead of under done refs. A release
// detaches the tree ([`detached`]), so that no free tree stands on a branch that a carry deletes. Where the knob reads `done-ref`,
// its default, the tree stays detached and the commit is kept under its done refs.

use std::path::Path;

use super::{git, text, tree_git_dir};

// Checks `tree`, handed out to `feature`'s `tasks`, out on its task branch at its HEAD where the knob of the clone at `common`
// reads `branch`. Returns the handout's line: that the tree stands on the branch, that it is left detached because the branch keeps
// a commit its base lacks, or that git could not check it out (the hand-in still keeps its commit on the branch). Empty at
// `done-ref`.
//
// A branch that stands is moved (`-B`) only where the tree's base holds its commit. A branch left from an earlier handout at a
// commit the base lacks may be the only ref to that commit, so it is left alone until this hold's hand-in replaces it; `build_on`
// applies the commit to the tree meanwhile.
//
// A batch's fix-up (`at`, its batch's ref) stands on `task/<repair>` ([`of_fixup`]) and not on a branch named for its tasks: a
// batch can hold so many tasks that git could not write the name's lock file within the file system's 255 bytes. Nothing is lost by
// it, since a fix-up's hand-in moves the batch's ref and never this branch.
//
// Public so that the lane's end-to-end test world can run this step too.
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
        .unwrap_or_else(|| l7r_text::names::branch_of(feature, &names));
    let at = tree.display();
    let full = format!("refs/heads/{branch}");
    let stands = git(tree, &["rev-parse", "-q", "--verify", &full]).0 == Some(0);
    if stands && git(tree, &["merge-base", "--is-ancestor", &full, "HEAD"]).0 != Some(0) {
        return format!("builder-tree: {at} is left detached: {branch} keeps a commit its base lacks, built on here uncommitted, until this hold's hand-in replaces it (hand-in-ref branch, 463 T162)\n");
    }
    // `-b` where the branch was not found: git then refuses rather than moving one that does stand
    let make = if stands { "-B" } else { "-b" };
    if git(tree, &["checkout", "-q", make, &branch]).0 == Some(0) {
        format!("builder-tree: {at} stands on its task branch {branch} (hand-in-ref branch, 463 T158)\n")
    } else {
        format!("builder-tree: {at} could NOT be checked out on its task branch {branch} (git checkout {make} failed): it stands detached, and its hand-in keeps its commit on the branch all the same\n")
    }
}

// The task branch a fix-up handed out at the ref `at` stands on: `task/<repair>` for the open fix-up entry with that ref, else
// `task/<batch>` from the id the ref names. None where `at` is no batch's ref.
fn of_fixup(common: &Path, at: &str) -> Option<String> {
    let batch = at.strip_prefix(super::start::BATCH)?;
    let id = l7r_queue::builder_queue::repairs::open(common)
        .into_iter()
        .find(|r| r.at == at)
        .map_or_else(|| batch.replace('/', "-"), |r| r.id);
    Some(format!("task/{id}"))
}

// Detaches `tree` where it stands, its work kept, where its HEAD names a task branch, and returns that branch's full name for
// [`dropped`]. It does not ask the knob, so that a tree still on a branch when the knob was set back to `done-ref` leaves it too.
// HEAD is read from its file in the tree's own git directory, and a tree that is detached already is left as it is.
pub(super) fn detached(tree: &Path) -> Option<String> {
    let head = tree_git_dir(tree)
        .ok()
        .and_then(|dir| std::fs::read_to_string(dir.join("HEAD")).ok())
        .unwrap_or_default();
    let on = head
        .trim()
        .strip_prefix("ref: ")
        .filter(|r| r.starts_with(l7r_lane_facts::ref_names::TASK_BRANCHES))?
        .to_owned();
    // HEAD alone is moved, off the branch and onto the commit it stands at: a checkout would look at every file to change none
    let at = text(&git(tree, &["rev-parse", "HEAD"]).1);
    git(tree, &["update-ref", "--no-deref", "HEAD", &at]);
    Some(on)
}

// Deletes the task branch of `feature`'s `tasks` in `clone` where it still stands at the base the registry records for `tree`'s
// hold. Such a branch holds no commit of its own; left standing, the next handout of those tasks would read it as a hand-in and try
// to carry the base commit. `update-ref -d <ref> <base>` deletes it only while it is still at that commit, so a branch that a
// hand-in moved is left, as is one with no recorded start.
//
// Called while the hold is still on the registry's entry, and after [`detached`], so that the tree no longer stands on the branch.
// `stood` is the branch that call returned, which is the one deleted where there is one.
pub(super) fn dropped(
    (common, clone): (&Path, &Path),
    tree: &Path,
    (tasks, feature): (&[String], &str),
    stood: Option<String>,
) {
    let Some(at) = l7r_text::builder_pool::started(common, tree) else {
        return;
    };
    let names: Vec<&str> = tasks.iter().map(String::as_str).collect();
    let full = stood
        .unwrap_or_else(|| format!("refs/heads/{}", l7r_text::names::branch_of(feature, &names)));
    git(clone, &["update-ref", "-d", &full, &at.base]);
}
