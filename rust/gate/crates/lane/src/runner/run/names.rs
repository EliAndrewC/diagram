//! HOW A SET OF SEVERAL FEATURES' CHANGES IS NAMED (feature 461 T101; split out of `run.rs` at the 1,000-line bar): its features in
//! order, its tasks as a status line says them, and each task as the landing's `T=` is given it.
//!
//! A TASK IS ITS OWN FEATURE'S (464 T129): a repair spanning features is handed in under its first change's feature, the other's
//! task named `<feature>:<task>` (464 T111, `l7r_shared::lane_log::own`) - so the landing's features ([`landing`]), its status line
//! ([`named`]) and its `T=` ([`tokens`]) read each task under its own feature, never `462:464:T82` or 464's T82 in 462's tasks.md.
//! [`features`] stays the hand-ins' own: a repair entry is filed under the feature its change was handed in under (T111's rule).
//!
//! WHAT A BATCH TICKS IS WHAT ITS HAND-INS COMPLETE (461 T250): the landing's `F=` and `T=` are read from [`ticked`], each hand-in
//! narrowed to the tasks its commit's message completes (`direct::completed`, 461 T247's reader) - so a measurement's `Leaves open:`
//! task is never ticked by its batch, as T247 made the other-route and direct-route ticks. The rest (a change's tasks for attribution,
//! a fix-up's entry, the status line) keep the done line's: a row names a task of `T=`, a superset of which still finds its change.

use std::path::Path;

use super::{git, HandIn};
use crate::snapshot::direct;

/// The features of `set`, each once, in the order their first change stands: the features the hand-ins were handed in under.
pub(super) fn features(set: &[&HandIn]) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for h in set {
        if !out.contains(&h.feature) {
            out.push(h.feature.clone());
        }
    }
    out
}

/// The features `set`'s landing names (464 T129): [`features`], then each task's own feature where a hand-in names another's, each
/// once, in the order it first stands.
pub(super) fn landing(set: &[&HandIn]) -> Vec<String> {
    let mut out = features(set);
    for (f, _) in set.iter().flat_map(|h| h.owned()) {
        if !out.contains(&f) {
            out.push(f);
        }
    }
    out
}

/// Whether `set`'s landing names several features: its tasks are then named `<feature>:<task>` ([`tokens`]).
pub(super) fn mixed(set: &[&HandIn]) -> bool {
    landing(set).len() > 1
}

/// The tasks of `set` as a status line names them: each feature and its tasks, the features in order (`461 T01 T02, 462 T05`).
pub(super) fn named(set: &[&HandIn]) -> String {
    let owned: Vec<(String, String)> = set.iter().flat_map(|h| h.owned()).collect();
    let of = |f: &String| {
        let tasks: Vec<&str> = owned
            .iter()
            .filter(|(g, _)| g == f)
            .map(|(_, t)| t.as_str())
            .collect();
        format!("{f} {}", tasks.join(" "))
    };
    let each: Vec<String> = landing(set).iter().map(of).collect();
    each.join(", ")
}

/// A change's tasks as the landing's `T=` names them and its first-pass rows name them back (461 T101): bare in a set of one
/// feature, as before, and `<feature>:<task>` where the set holds several (`mixed`), so 461's T101 and 462's T101 are two tasks -
/// each under its own feature (464 T129).
pub(super) fn tokens(h: &HandIn, mixed: bool) -> Vec<String> {
    let token = |(f, t): (String, String)| if mixed { format!("{f}:{t}") } else { t };
    h.owned().into_iter().map(token).collect()
}

/// The landing's `F=` features, whether they are several and its `T=` tasks ([`landing`], [`tokens`]) over `set` with each hand-in
/// narrowed to the tasks its commit's message completes, read in `tree` (461 T250). A hand-in left with none names no task and no
/// feature: `make land` refuses an `F=` feature `T=` names no task of. Where EVERY hand-in is left with none the landing is TICKLESS
/// (461 T262): `F=` the set's first feature alone (the filing one, whose spec directory the landing runs under) and `T=` empty, which
/// `make land` takes under `L7R_LANE_BATCH` - the work lands, nothing is ticked. WHY: T250 fell back to the done lines' tasks here,
/// so a batch of measurements that completed nothing ticked every task their messages left open.
pub(super) fn ticked(tree: &Path, set: &[&HandIn]) -> (Vec<String>, bool, Vec<String>) {
    let narrowed: Vec<HandIn> = set
        .iter()
        .map(|h| direct::completed(tree, h))
        .filter(|h| !h.tasks.is_empty())
        .collect();
    if narrowed.is_empty() {
        return (
            features(set).into_iter().take(1).collect(),
            false,
            Vec::new(),
        );
    }
    let named: Vec<&HandIn> = narrowed.iter().collect();
    let features = landing(&named);
    let mixed = features.len() > 1;
    let tasks = once(named.iter().flat_map(|h| tokens(h, mixed)));
    (features, mixed, tasks)
}

/// A change as attribution reads it: the paths its commit touches against its parent, and its tasks as the landing was given them
/// ([`tokens`]).
pub(super) fn change_of(tree: &Path, h: &HandIn, mixed: bool) -> crate::attribute::Change {
    let files = git(
        tree,
        &[
            "diff-tree",
            "--no-commit-id",
            "--name-only",
            "-r",
            &h.commit,
        ],
    )
    .1
    .lines()
    .map(str::to_owned)
    .collect();
    crate::attribute::Change {
        files,
        tasks: tokens(h, mixed),
    }
}

/// Each of `tasks` once, in their order: a change carried ahead of its successor (477 T175, `batch::chained`) shares the successor's
/// tasks, which the landing's `T=` names once.
fn once(tasks: impl Iterator<Item = String>) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for t in tasks {
        if !out.contains(&t) {
            out.push(t);
        }
    }
    out
}

#[cfg(test)]
#[test]
fn a_task_two_changes_of_the_set_share_is_named_once() {
    let tasks = ["T13", "T13", "T03", "T14", "T03"].map(str::to_owned);
    assert_eq!(once(tasks.into_iter()), ["T13", "T03", "T14"]);
}
