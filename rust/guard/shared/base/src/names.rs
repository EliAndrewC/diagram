// The names that several modules share: the file names of the logs, the queue and the lane, and their refs and tags. They stand in
// a module that uses no other of the crate, so that a module which needs one constant does not come to depend on the whole queue or
// lane, and import cycles do not grow out of it.

use std::path::{Path, PathBuf};

// The queue's file, in a feature's directory.
pub const QUEUE_FILE: &str = "queue.txt";
// The pool's log, in the git common directory, where `make builder-done` writes a `done` line.
pub const POOL_LOG: &str = "builder-pool.log";
// The hand-ins' `built_on` lists, beside [`POOL_LOG`] and out of its lines: a `done` line's commit and the commits its base held.
pub const POOL_BUILT: &str = "builder-pool-built.jsonl";
// Where a done commit is kept until it is carried: `refs/l7r/done/<feature>-<task>`.
pub const DONE_REFS: &str = "refs/l7r/done/";
// A paperwork tree's name before its dispatch's (`make paperwork-tree`).
pub const PAPERWORK_PREFIX: &str = "paperwork-";
// The lane's directory, in the git common directory.
pub const LANE_DIR: &str = "l7r-lane";
// The lane's log, in [`LANE_DIR`].
pub const LANE_LOG: &str = "lane.jsonl";
// The tag of a measurement's task, which `builder_brief::measurement` reads as it does `[measure]`.
pub const MEASUREMENT_TAG: &str = "[measurement]";
// The branch that a hand-in lands on where the knob `hand-in-base` is `staged`. The correctness tier promotes it to `develop`.
pub const STAGING: &str = "refs/heads/staging";

// Whether `exe`, a command line's first word or a process's `comm`, names a program of the gate: `l7r-gate`, or an area's own
// `l7r-gate-<area>`, which a tree whose tools differ from the kept build runs for that area's verbs. A reader of a process table
// should ask this and not compare the name with `l7r-gate`, or it takes a runner that an area's program started for none. The
// launcher, `l7r-gate.sh`, is no program of the gate.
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

// The key of the standalone tasks (`S123`, 498 T24), where a feature's is its number: the tools that work a task take it by its feature
// and its id, and a standalone task has no feature.
pub const STANDALONE: &str = "standalone";

// Whether `word` is a feature's key: its number, or [`STANDALONE`].
#[must_use]
pub fn is_key(word: &str) -> bool {
    word == STANDALONE || (!word.is_empty() && word.bytes().all(|b| b.is_ascii_digit()))
}

// The key of the feature whose directory is named `name`: the number the name opens with, or [`STANDALONE`] of the standalone tasks'
// `standalone-tasks`; empty for any other name.
#[must_use]
pub fn key_of(name: &str) -> String {
    let key = name.split('-').next().unwrap_or_default();
    if key == STANDALONE {
        return key.to_owned();
    }
    name.chars().take_while(char::is_ascii_digit).collect()
}

// The key the task `id` is worked under, where its caller gave `feature`: a standalone task's is [`STANDALONE`] whatever was given, so
// `S123` alone names it.
#[must_use]
pub fn key_for<'a>(feature: &'a str, id: &str) -> &'a str {
    if crate::py_text::is_standalone(id) {
        STANDALONE
    } else {
        feature
    }
}
// The seconds the guards took, in the guard log's directory: the guards write a row each (`hooks/src/protocol/timing.rs`), and the
// coordinator's watchdog reads which hook was slow.
pub const STOP_TIMING: &str = "stop-timing.tsv";
// The hourly disk sweep's record in the lane's directory, a line a sweep that ended: the guard writes it (`sweep/hourly.rs`), and the
// lane's runners and the coordinator's watchdog read when the last one ended.
pub const DISK_SWEEP: &str = "disk-sweep.jsonl";
// GUESS knob: a sweep that freed less than this many gigabytes of a disk freed next to nothing. It then records what it passed over there,
// and the watchdog says so while the disk goes on filling.
// PROCESS: DISK_SWEPT_BY_AGE.swept_hourly
pub const SWEEP_LITTLE_GB: f64 = 1.0;
pub const SWEEP_LITTLE_KNOB: &str = "L7R_SWEEP_LITTLE_GB";

// The feature and the bare id of `task`, one of `feature`'s hand-in. A hand-in may name another feature's task, `<feature>:<task>`,
// as a repair that spans features does; a bare id is `feature`'s own, but a standalone task's ([`key_for`]). A reader that matches a task to a `tasks.md` or a done ref
// should ask this: with the prefix left on, the task is looked for in the wrong feature's file, and the colon makes the ref's name
// invalid.
#[must_use]
pub fn own<'a>(feature: &'a str, task: &'a str) -> (&'a str, &'a str) {
    task.split_once(':')
        .filter(|(f, t)| !f.is_empty() && !t.is_empty())
        .unwrap_or((key_for(feature, task), task))
}

// The branch that a handout of `feature`'s `tasks` makes, `task/<feature>-<T1>[+<T2>...]` (`l7r_lane::task_refs` says why). Each
// task is read by its own feature ([`own`]), which is named again where it is not the first task's. No task gives
// `task/<feature>-`, which stands for none (`l7r_lane_facts::ref_names::names`).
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
