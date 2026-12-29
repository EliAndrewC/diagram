// THE RANKING'S SPEC READS: a feature's open boxes and plan read through the ranking's shared [`super::super::Reads`], and the
// feature directories a ranking will ask, preloaded in one git call a set at `staging`, where a `git show` a file would start
// dozens of processes a ranking.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use super::{Ground, Policy};
use karo_records::features::archive::plan_parts;
use karo_records::features::task_view;
use karo_text::builder_pool::Tree;

// The open boxes of `dir`'s tasks.md, in order: id and the rest of the line; and its plan's checklist headings, which
// `perf::performance` reads.
//
// `staging`'s copies (`facts::spec_text`): a task filed onto `staging` is ranked at once, as the
// brief reads it.
pub(super) fn boxes(dir: &Path, reads: &super::super::Reads) -> (Vec<(String, String)>, String) {
    boxes_by(&|n| reads.spec(dir, n))
}

// The open boxes of [`boxes`] alone, the plan not read.
pub(super) fn open_boxes(dir: &Path, reads: &super::super::Reads) -> Vec<(String, String)> {
    open_by(&|n| reads.spec(dir, n))
}

fn open_by(read: &dyn Fn(&str) -> String) -> Vec<(String, String)> {
    read(karo_records::features::tasks::OPEN)
        .lines()
        .filter_map(|l| l.trim_start().strip_prefix("- [ ] "))
        .filter_map(|l| {
            let (id, rest) = l.split_once(' ').unwrap_or((l, ""));
            karo_text::py_text::is_task(id).then(|| (id.to_owned(), rest.to_owned()))
        })
        .collect()
}

// [`boxes`] read by `read` (a file's name to its text): a ranking's shared reads, or [`super::super::facts::spec_text`] alone.
pub(super) fn boxes_by(read: &dyn Fn(&str) -> String) -> (Vec<(String, String)>, String) {
    let open = open_by(read);
    // the whole plan where `read` reads it, its rolled-over parts too, a part without its sections of open tasks: `read` gives plan.md
    // with their files' text
    let ids: Vec<&str> = open.iter().map(|(id, _)| id.as_str()).collect();
    let plan = plan_parts::full_with(&|n| match n {
        plan_parts::PLAN => Some(read(n)),
        part => Some(task_view::apart_from(&read(part), &ids)),
    });
    (open, plan)
}

// The directories a ranking reads first: those of the record's features, the held trees and the pool's
// hand-ins (`on_main::read_from` asks each hand-in's feature, a `git show` apiece outside this set).
pub(super) fn first(
    clone: &Path,
    policy: &Policy,
    held: &[Tree],
    reads: &super::super::Reads,
) -> Vec<PathBuf> {
    policy
        .features
        .keys()
        .map(String::as_str)
        .chain(held.iter().map(|t| t.feature.as_str()))
        .chain(reads.hand_in_keys())
        .filter_map(|k| dir_of(clone, k))
        .collect()
}

// The directories of the features `g` puts forward - unqueued, its unlisted and bugfix tasks', those owed their tick or
// promotion, and the repairs' - which the gather reads.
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

// a test build counts the specs directory's listings
#[cfg(test)]
thread_local! {
    // How many times `specs/` was listed for [`dir_of`] on this thread.
    // PROCESS: NONE (a test build's counter)
    pub(super) static LISTED: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

// The directory of the feature keyed `key`, under `clone/specs`: the first by name of its key holding a tasks.md. The listing is
// kept for a ranking's length (`memo::kept`), since a ranking asks many features' directories and each listing reads hundreds of
// entries.
pub(super) fn dir_of(clone: &Path, key: &str) -> Option<PathBuf> {
    if key == karo_text::names::STANDALONE {
        return Some(karo_records::features::spec_dir::dir(clone, key));
    }
    // shared, not copied: the memo hands each ask a clone of what it keeps
    let dirs = super::super::memo::kept("spec-dirs", clone, || std::rc::Rc::new(spec_dirs(clone)));
    dirs.iter()
        .filter(|(k, _)| k == key)
        .map(|(_, d)| d)
        .find(|d| karo_records::features::spec_dir::has_tasks(d))
        .cloned()
}

// Every feature directory of `clone` with its key, in number order: [`dir_of`]'s listing, kept for a ranking's length.
fn spec_dirs(clone: &Path) -> Vec<(String, PathBuf)> {
    #[cfg(test)]
    LISTED.set(LISTED.get() + 1);
    karo_records::features::spec_dir::all(clone)
        .into_iter()
        .map(|d| (super::super::key_of(&d), d))
        .collect()
}

#[cfg(test)]
mod tests;
