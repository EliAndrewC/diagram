// THE RANKING'S SPEC READS (472 T13, moved out of `policy.rs` at the 1,000-line bar): a feature's open boxes and plan read through
// the ranking's shared [`super::super::Reads`], and the feature directories a ranking will ask, preloaded in one git call a set at
// `staged` - a `make builder-next` asked 65 `git show`s of 33 files before (observed 2026-12-02, a git shim on PATH).
// GUARD_EDIT_OK: 472 T13 - the ranking's spec reads, moved here from policy.rs

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use super::{Ground, Policy}; // GUARD_EDIT_OK: 477 T356 r447 - dir_of now defined here
use l7r_base::builder_pool::Tree;

// The open boxes of `dir`'s tasks.md, in order: id and the rest of the line; and its plan's checklist headings, which
// `set_down_hooks::performance` reads.
//
// At `hand-in-base` `staged`, `staging`'s copies (464 T154, `facts::spec_text`): a task filed onto `staging` is ranked at once, as
// the brief reads it.
pub(super) fn boxes(dir: &Path, reads: &super::super::Reads) -> (Vec<(String, String)>, String) {
    boxes_by(&|n| reads.spec(dir, n))
}

// [`boxes`] read by `read` (a file's name to its text): a ranking's shared reads, or [`super::super::facts::spec_text`] alone.
pub(super) fn boxes_by(read: &dyn Fn(&str) -> String) -> (Vec<(String, String)>, String) {
    // GUARD_EDIT_OK: 477 T330 the open boxes read whole, a rolled-over tasks.md's parts too
    let open = l7r_records::features::archive::tasks_parts::full_with(&|n| Some(read(n)))
        .lines()
        .filter_map(|l| l.trim_start().strip_prefix("- [ ] "))
        .filter_map(|l| {
            let (id, rest) = l.split_once(' ').unwrap_or((l, ""));
            l7r_base::py_text::is_task(id).then(|| (id.to_owned(), rest.to_owned()))
        })
        .collect();
    // the whole plan where `read` reads it, its rolled-over parts too (477 T329)
    let plan = l7r_records::features::archive::plan_parts::full_with(&|n| Some(read(n)));
    (open, plan)
}

// The directories a ranking reads first: the queues', `queues`, and those of the record's features, the held trees and the pool's
// hand-ins (472 T31: `on_main::read` asks each hand-in's feature, 10 `git show`s a `make builder-next` outside this set).
pub(super) fn first(
    clone: &Path,
    queues: &[PathBuf],
    policy: &Policy,
    held: &[Tree],
    reads: &super::super::Reads,
) -> Vec<PathBuf> {
    let mut out = queues.to_vec();
    out.extend(
        policy
            .features
            .keys()
            .map(String::as_str)
            .chain(held.iter().map(|t| t.feature.as_str()))
            .chain(reads.hand_in_keys())
            .filter_map(|k| dir_of(clone, k)),
    );
    out
}

// The directories of the features `g` puts forward - unqueued, its unlisted and bugfix tasks', those owed their tick or landing,
// and the repairs' - which the gather reads.
pub(super) fn ground(g: &Ground) -> Vec<PathBuf> {
    let keys: BTreeSet<&str> = g
        .unqueued
        .iter()
        .map(String::as_str)
        .chain(
            g.unlisted
                .iter()
                .map(|u| u.tasks.as_str())
                .chain(g.bugfixes.iter().map(String::as_str))
                .chain(g.on_main.iter().map(String::as_str))
                .filter_map(|t| t.split(' ').next()),
        )
        .chain(g.repairs.iter().map(|r| r.key.as_str()))
        .collect();
    keys.into_iter()
        .filter_map(|k| dir_of(g.clone, k))
        .collect()
}

// GUARD_EDIT_OK: feature 477 T356 - a test build counts the specs directory's listings (moved from policy.rs by r447)
#[cfg(test)]
thread_local! {
    // How many times `specs/` was listed for [`dir_of`] on this thread (477 T356).
    // PROCESS: NONE (a test build's counter)
    pub(super) static LISTED: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

// A feature directory's name for its key, under `clone/specs`: the first by name of its key holding a tasks.md.
// GUARD_EDIT_OK: feature 477 T356 - a slow guard: the specs directory listed once a ranking (`memo::kept`), not once an ask
pub(super) fn dir_of(clone: &Path, key: &str) -> Option<PathBuf> {
    // shared, not copied: the memo hands each ask a clone of what it keeps
    let dirs = super::super::memo::kept("spec-dirs", clone, || std::rc::Rc::new(spec_dirs(clone)));
    dirs.iter()
        .filter(|(k, _)| k == key)
        .map(|(_, d)| d)
        .find(|d| d.join("tasks.md").is_file())
        .cloned()
}

// Every entry of `clone/specs` with its key, sorted by path: [`dir_of`]'s listing, kept for a ranking's length.
fn spec_dirs(clone: &Path) -> Vec<(String, PathBuf)> {
    #[cfg(test)]
    LISTED.set(LISTED.get() + 1);
    let mut dirs: Vec<(String, PathBuf)> = std::fs::read_dir(clone.join("specs"))
        .into_iter()
        .flatten()
        .filter_map(Result::ok)
        .map(|e| e.path())
        .map(|d| (super::super::key_of(&d), d))
        .collect();
    dirs.sort_by(|a, b| a.1.cmp(&b.1));
    dirs
}

#[cfg(test)]
mod tests;
