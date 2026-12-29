// How a set of several features' changes is named: its features in order, its tasks as a status line says them, and each task as
// the landing's `T=` is given it.
//
// A task is its own feature's. A repair that spans features is handed in under its first change's feature, with another's task
// written `<feature>:<task>` (`karo_text::names::own`). So the landing's features ([`landing`]), its status line ([`named`]) and
// its `T=` ([`tokens`]) read each task under its own feature. Otherwise another feature's task would be looked for in the
// `tasks.md` of the feature it was handed in under. [`features`] stays the hand-ins' own, since a repair entry is filed under the
// feature its change was handed in under.
//
// The landing's `F=` and `T=` come from [`ticked`], which narrows each hand-in to the tasks that its commit's message completes
// (`direct::completed`), so a task that a message says it leaves open is not landed as done. The other readers of a change's tasks
// - the attribution, a fix-up's entry, the status line - keep all of them: a row names a task of `T=`, and a wider list still
// finds its change.

use std::path::Path;

use super::{git, HandIn};
use crate::snapshot::direct;

// The features of `set` that its hand-ins were handed in under, each once, in the order their first change stands.
#[must_use]
pub fn features(set: &[&HandIn]) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for h in set {
        if !out.contains(&h.feature) {
            out.push(h.feature.clone());
        }
    }
    out
}

// The features that `set`'s landing names, each once, in the order they first stand: [`features`], then the features of the tasks
// a hand-in names of another.
#[must_use]
pub fn landing(set: &[&HandIn]) -> Vec<String> {
    let mut out = features(set);
    for (f, _) in set.iter().flat_map(|h| h.owned()) {
        if !out.contains(&f) {
            out.push(f);
        }
    }
    out
}

// Whether `set`'s landing names several features: its tasks are then named `<feature>:<task>` ([`tokens`]).
#[must_use]
pub fn mixed(set: &[&HandIn]) -> bool {
    landing(set).len() > 1
}

// The tasks of `set` as a status line names them: each feature and its tasks, the features in order (`461 T01 T02, 462 T05`).
#[must_use]
pub fn named(set: &[&HandIn]) -> String {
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

// A change's tasks as the landing's `T=` names them, and as its first-pass rows name them back: bare in a set of one feature, and
// `<feature>:<task>` where the set holds several (`mixed`), so that two features' tasks of one number are told apart.
#[must_use]
pub fn tokens(h: &HandIn, mixed: bool) -> Vec<String> {
    let token = |(f, t): (String, String)| if mixed { format!("{f}:{t}") } else { t };
    h.owned().into_iter().map(token).collect()
}

// The landing's `F=` features, whether they are several, and its `T=` tasks, with each hand-in of `set` narrowed to the tasks that
// its commit's message completes, read in `tree`. A hand-in left with none names no task and no feature, because `make land`
// refuses an `F=` feature that `T=` names no task of.
//
// Where every hand-in is left with none, `F=` is the set's first feature, whose spec directory the landing runs under, and `T=` is
// empty, which `make land` takes only from the lane (`KARO_LANE_BATCH`): the work lands and no task is named. Falling back on all
// the tasks there would mark as done what the messages leave open.
#[must_use]
pub fn ticked(tree: &Path, set: &[&HandIn]) -> (Vec<String>, bool, Vec<String>) {
    let narrowed: Vec<HandIn> = set.iter().map(|h| direct::completed(tree, h)).collect();
    ticked_of(set, &narrowed)
}

// [`ticked`], with `narrowed` the set's hand-ins, each narrowed to the tasks its message completes.
fn ticked_of(set: &[&HandIn], narrowed: &[HandIn]) -> (Vec<String>, bool, Vec<String>) {
    let narrowed: Vec<&HandIn> = narrowed.iter().filter(|h| !h.tasks.is_empty()).collect();
    if narrowed.is_empty() {
        return (
            features(set).into_iter().take(1).collect(),
            false,
            Vec::new(),
        );
    }
    let features = landing(&narrowed);
    let mixed = features.len() > 1;
    let tasks = once(narrowed.iter().flat_map(|h| tokens(h, mixed)));
    (features, mixed, tasks)
}

// A change as the attribution reads it: the paths its commit touches against its parent, and its tasks as the landing was given
// them ([`tokens`]).
pub fn change_of(tree: &Path, h: &HandIn, mixed: bool) -> crate::attribute::Change {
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

// Each of `tasks` once, in their order. A change carried ahead of its successor (`batch::chained`) shares the successor's tasks,
// which `T=` names once.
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
mod tests;
