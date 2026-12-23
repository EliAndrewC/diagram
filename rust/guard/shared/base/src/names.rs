// THE NAMES EVERY PIECE SHARES (494 T39): the logs', the queue's and the lane's file names, the refs and tags that modules under the
// builders' queue and the lane read too. They stood in `builder_queue` and `lane_wake`, so a module asking for one constant reached
// the whole queue, part of the import cycle of 27 modules 494 T16 measured
// (`docs/records/measurements/2026-12-18/494-t16-shared-guard-split/results.md`). This module names no other of the crate.
// GUARD_EDIT_OK: feature 494 T39 - constants moved to a lower module, no behavior changed

use std::path::{Path, PathBuf};

// The queue's file, in a feature's directory.
pub const QUEUE_FILE: &str = "queue.txt";
// The pool's log, in the git common directory, where `make builder-done` writes a `done` line.
pub const POOL_LOG: &str = "builder-pool.log";
// Where a done commit is kept until it is carried: `refs/l7r/done/<feature>-<task>`.
pub const DONE_REFS: &str = "refs/l7r/done/";
// A paperwork tree's name before its dispatch's (`make paperwork-tree`).
pub const PAPERWORK_PREFIX: &str = "paperwork-";
// The lane's directory, in the git common directory.
pub const LANE_DIR: &str = "l7r-lane";
// The lane's log, in [`LANE_DIR`].
pub const LANE_LOG: &str = "lane.jsonl";
// GUARD_EDIT_OK: feature 477 T649 - the measurement class's tag, read beside `[measure]` by the brief's measurement reading
// The measurement class's tag (477 T649), read with `[measure]` by `builder_brief::measurement`.
pub const MEASUREMENT_TAG: &str = "[measurement]";
// The tools' branch a hand-in lands on at `hand-in-base` `staged` (461 plan D17), promoted to `develop` by the correctness tier.
pub const STAGING: &str = "refs/heads/staging";

// GUARD_EDIT_OK: feature 501 T45 - fixing guards that miss a live process: an area program is the gate too
// Whether `exe`, a command line's first word or a process's `comm`, names a program of the gate: `l7r-gate`, or an area's own
// `l7r-gate-<area>` (499 T38), which a tree whose tools differ from the kept build runs for the area's verbs. Every reader of a
// process table asks it here (501 T45): each compared the name with `l7r-gate` alone, so a runner started by an area program was read
// as no runner. The launcher (`l7r-gate.sh`) is none.
#[must_use]
pub fn is_gate(exe: &str) -> bool {
    let name = exe.rsplit('/').next().unwrap_or_default();
    name.strip_prefix("l7r-gate").is_some_and(|rest| {
        rest.is_empty()
            || rest.strip_prefix('-').is_some_and(|area| {
                !area.is_empty() && area.bytes().all(|b| b.is_ascii_lowercase())
            })
    })
}

// The lane's directory under the git common directory `common`.
#[must_use]
pub fn lane_dir(common: &Path) -> PathBuf {
    common.join(LANE_DIR)
}

// GUARD_EDIT_OK: feature 494 T40 - moved from the lane's modules, since the pool's registry names a task branch too (490 T69), no behavior changed
// A task of `feature`'s hand-in read as ITS OWN feature's (464 T129): `<feature>:<task>` - another feature's task of a repair
// spanning features, as `builder_queue::repairs::tasks_of` names it (464 T111) and `make builder-done T=T621,464:T82 F=462` hands
// it in - is that feature's task; a bare id is `feature`'s. WHY: the lane, the landing and the tick read a hand-in's tasks against
// its one feature, so 464's T82 was looked for in 462's tasks.md, prefixed again as `462:464:T82` in a set of several features, and
// kept under the invalid done ref `462-464:T82`. Every reader that matches a task to a tasks.md or a done ref asks here.
#[must_use]
pub fn own<'a>(feature: &'a str, task: &'a str) -> (&'a str, &'a str) {
    task.split_once(':')
        .filter(|(f, t)| !f.is_empty() && !t.is_empty())
        .unwrap_or((feature, task))
}

// The branch a handout of `feature`'s `tasks` makes, `task/<feature>-<T1>[+<T2>...]` (`l7r_lane::task_refs` says why), each task read by its own
// feature ([`own`]). No task gives `task/<feature>-`, which stands for none (`task_refs::names`).
#[must_use]
pub fn branch_of(feature: &str, tasks: &[&str]) -> String {
    let owned: Vec<(&str, &str)> = tasks.iter().map(|t| own(feature, t)).collect();
    let lead = owned.first().map_or(feature, |(f, _)| *f);
    let segments: Vec<String> = owned
        .iter()
        .enumerate()
        .map(|(i, (f, t))| {
            if i > 0 && *f == lead {
                (*t).to_owned()
            } else {
                format!("{f}-{t}")
            }
        })
        .collect();
    if segments.is_empty() {
        format!("task/{feature}-")
    } else {
        format!("task/{}", segments.join("+"))
    }
}

#[cfg(test)]
mod tests;
