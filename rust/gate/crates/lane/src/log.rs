//! THE LANE'S LOG AND ITS COMPUTED STATES (feature 461 T11, plan D8, `data-model.md`): one JSON line a transition in
//! `l7r-lane/lane.jsonl` of the git common directory, shared by the clone, the pool trees and the lane's tree; and the states of a
//! hand-in and of a batch, COMPUTED from the pool log's `done` lines, the done refs, `origin/main` and this log - never typed into
//! a file (the queue's rule, `l7r_shared::builder_queue`), so a runner that dies is restarted with nothing to repair. Why a log and
//! not a state file the runner rewrites: the night of 2026-11-27's causes were "partly inferred: several attempts overwrote one
//! log" (spec), and a rewritten file is lost or stale on a crash where a log replayed is not (D8, convention: the pool's log).
//!
//! THE STATES ARE READ IN `l7r_shared::lane_log` (461 T63), re-exported here under their old names (`log::state`, `log::batches`,
//! `log::HandIn`, ...): the Stop rule (`l7r_shared::lane_wake::holds`) reads the same functions, where the guard reaches no gate
//! crate, so a change to a batch's or a hand-in's state moves it too. Its module doc holds the states' rules and their labels; this
//! module keeps the repairs open, and re-exports the log's path and its writer, `l7r_shared::lane_log::write`'s since 461 T131 (the
//! land crate's taking of main writes the log too, and cannot build on this crate).

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::path::Path;

pub use l7r_shared::lane_log::{
    batches, hand_ins, lines_of, names, on_lane, state, state_of, states, superseded, Batch,
    BatchState, HandIn, HandInState, Mentions, World,
};
use serde_json::Value;

/// The lane's directory, in the git common directory: the read mark's (`l7r_shared::lane_wake`, 461 T20), so the prompt hook and
/// `make lane-wait` read the log this writes.
pub const DIR: &str = l7r_shared::lane_wake::DIR;
/// The log's file, in [`DIR`].
pub const FILE: &str = l7r_shared::lane_wake::FILE;
pub use l7r_shared::lane_log::write::{append, path, EVENTS};

/// The lane's log under `common`, read.
#[must_use]
pub fn read(common: &Path) -> Vec<Value> {
    lines_of(&path(common))
}

/// THE COMMITS OF `hand_ins` READ AS LANDED ON `rev` (461 T79), the `on_main` every caller hands [`state`] through [`World`]: those
/// `rev` holds (`builder_done::held_by`, the carried rule), and those whose every task `rev` ticks, its commit carried or not - a
/// task landed from another commit (462 T278 from its closing half's, 2026-11-28) refuses its first pass `already ticked`, which the
/// lane read as a red of the change and ejected as a repair with nothing to repair. One read of the tasks a feature. EJECTED BEFORE
/// LANDED (461 T136, plan D21's table): those `log` (the lane's) reads ejected are left out (`l7r_shared::lane_log::less_ejected`),
/// so neither a state, nor the step's deletion of a landed change's done ref, reads a change reverted on a shared branch as landed.
#[must_use]
pub fn landed_on(dir: &Path, rev: &str, hand_ins: &[HandIn], log: &[Value]) -> BTreeSet<String> {
    let commits: Vec<String> = hand_ins.iter().map(|h| h.commit.clone()).collect();
    let held = l7r_gate_task::builder_done::held_by(dir, rev, &commits);
    let mut texts = l7r_shared::speckit::tasks::TextsAt::new(dir, rev);
    landed_given(&held, &mut texts, hand_ins, log)
}

/// [`landed_on`] over `held` (those of a superset of `hand_ins`' commits `rev` holds, `builder_done::held_by`'s) and `texts` (`rev`'s
/// tasks, read once a feature and shared with the caller's other readers) - `make lane`'s, which asks git once for every commit it
/// reads (470 T97). The features of every hand-in not held are read together, one `ls-tree` and two `cat-file`s for all.
pub fn landed_given(
    held: &BTreeSet<String>,
    texts: &mut l7r_shared::speckit::tasks::TextsAt,
    hand_ins: &[HandIn],
    log: &[Value],
) -> BTreeSet<String> {
    let mut out: BTreeSet<String> = hand_ins
        .iter()
        .filter(|h| held.contains(&h.commit))
        .map(|h| h.commit.clone())
        .collect();
    // a hand-in already held is not asked its ticks: a feature's tasks read only for one that may need them (470 T95)
    let asked: Vec<&HandIn> = hand_ins
        .iter()
        .filter(|h| !h.tasks.is_empty() && !out.contains(&h.commit))
        .collect();
    let owned: Vec<Vec<(String, String)>> = asked.iter().map(|h| h.owned()).collect();
    let keys: Vec<&str> = owned.iter().flatten().map(|(f, _)| f.as_str()).collect();
    texts.prefetch(&keys);
    for (h, owned) in asked.into_iter().zip(owned) {
        // each task in its own feature's tasks.md (464 T129: a repair spanning features names another's `<feature>:<task>`)
        let all = owned
            .iter()
            .all(|(f, t)| l7r_shared::speckit::tasks::archived(texts.get(f), t));
        if all {
            out.insert(h.commit.clone());
        }
    }
    l7r_shared::lane_log::less_ejected(out, log)
}

/// THE EJECTED HAND-INS OF `hand_ins` THEIR REPAIR LANDED ON `rev` (468 T127), each with that repair's id: ejected by `log` (the
/// lane's), whose last `eject` line names a repair a `done` line of `pool` (the pool's log) answers (`repair_of`) with a commit `rev`
/// holds (`builder_done::held_by`) - whatever route the repair took: forward over the change or in place of it, handed in or an
/// integrate repair with no `handed_in` and no done ref. WHY: such an answer is no change of any batch (`snapshot::review_only`, never
/// ticked), so 468 T93's hand-in 1160ebd1a2, repaired forward by r179's 9da3564294 and landed with it by lane-129, stayed
/// `ejected -> repair r179` and unticked on main until the session ticked it by hand. One git walk, asked only where one is ejected.
#[must_use]
pub fn repaired_on(
    dir: &Path,
    rev: &str,
    hand_ins: &[HandIn],
    log: &[Value],
    pool: &[Value],
) -> BTreeMap<String, String> {
    let r = Repaired::of(hand_ins, log, pool);
    if r.answers.is_empty() {
        return BTreeMap::new();
    }
    let held = l7r_gate_task::builder_done::held_by(dir, rev, &r.commits());
    r.on(&held)
}

/// [`repaired_on`] read in two steps (470 T97): the ejected hand-ins and their repairs' answering commits first, from the logs
/// alone; then, given the commits a rev holds ([`Repaired::on`]), those answered there - so `make lane` asks git once for these and
/// its hand-ins together.
pub struct Repaired<'a> {
    ejected: Vec<(&'a HandIn, &'a str)>,
    answers: Vec<(&'a str, String)>,
}

impl<'a> Repaired<'a> {
    /// The ejected of `hand_ins` by `log` (the lane's) and the `done` lines of `pool` answering their repairs.
    #[must_use]
    pub fn of(hand_ins: &'a [HandIn], log: &'a [Value], pool: &'a [Value]) -> Self {
        // one index of the log, not a scan of it a hand-in (470 T95: 0.56 s of `make lane` at 1,044 hand-ins)
        let index = Mentions::new(log);
        let ejected: Vec<(&HandIn, &str)> = hand_ins
            .iter()
            .filter(|h| index.ejected(&h.commit, log))
            .filter_map(|h| {
                let eject = index.lines(&h.commit, log).rev().find(|l| {
                    l["event"] == "eject"
                        && l["change"].as_str().is_some_and(|c| names(&h.commit, c))
                })?;
                Some((h, eject["repair"].as_str().filter(|r| !r.is_empty())?))
            })
            .collect();
        let answers: Vec<(&str, String)> = pool
            .iter()
            .filter(|x| x["event"] == "done")
            .filter_map(|x| Some((x["repair_of"].as_str()?, x["commit"].as_str()?.to_owned())))
            .filter(|(r, _)| ejected.iter().any(|(_, e)| e == r))
            .collect();
        Self { ejected, answers }
    }

    /// The answering commits, the ones to ask a rev for.
    #[must_use]
    pub fn commits(&self) -> Vec<String> {
        self.answers.iter().map(|(_, c)| c.clone()).collect()
    }

    /// Each ejected hand-in whose repair an answer of `held` (the commits the rev holds) answered, with that repair's id.
    #[must_use]
    pub fn on(self, held: &BTreeSet<String>) -> BTreeMap<String, String> {
        let answers = self.answers;
        self.ejected
            .into_iter()
            .filter(|(_, r)| answers.iter().any(|(a, c)| a == r && held.contains(c)))
            .map(|(h, r)| (h.commit.clone(), r.to_owned()))
            .collect()
    }
}

/// THE `flaky` LINES READ (461 T127; their writer `runner::run::flaky`): before it nothing read them, so a suite filed flaky stayed
/// unfixed until someone read the log. A batch's lines (`lines`, from its `batch` line on), one indented row each for `make lane`:
/// its attempt, the suites green alone, whether the set ran again, the kept logs.
pub(crate) fn flaky_rows(lines: &[Value]) -> String {
    let strs = |l: &Value, k: &str| -> Vec<String> {
        l[k].as_array()
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
            .map(str::to_owned)
            .collect()
    };
    let mut out = String::new();
    for l in lines.iter().filter(|l| l["event"] == "flaky") {
        let again = if l["again"] == true {
            ", the set run again"
        } else {
            ""
        };
        let logs = strs(l, "logs");
        let kept = if logs.is_empty() {
            "no kept log".to_owned()
        } else {
            format!("kept: {}", logs.join(", "))
        };
        let _ = writeln!(
            out,
            "  flaky at attempt {}: {} green alone{again} ({kept})",
            l["n"],
            strs(l, "suites").join(", ")
        );
    }
    out
}

/// The clause a batch's ending `owed` line ends with (461 T127): the suites its `flaky` lines filed, each once, counted and named -
/// empty where it filed none.
pub(crate) fn flaky_said(lines: &[Value]) -> String {
    let mut suites: Vec<&str> = Vec::new();
    for s in lines
        .iter()
        .filter(|l| l["event"] == "flaky")
        .flat_map(|l| l["suites"].as_array().into_iter().flatten())
        .filter_map(Value::as_str)
    {
        if !suites.contains(&s) {
            suites.push(s);
        }
    }
    if suites.is_empty() {
        return String::new();
    }
    format!(
        "; {} suite(s) flaky, green alone: {} (make lane names the kept logs)",
        suites.len(),
        suites.join(", ")
    )
}

/// The repair entries open under the git common directory `common`, by id, in the order filed: the queue's reader's
/// (`l7r_shared::builder_queue::repairs::open`, 461 T16) - filed, ejected, unanswered by a `repair_of` and not superseded by a later
/// hand-in of its task - so `make lane` says the repairs `make builder-next` offers (461 T65), one rule in one place.
#[must_use]
pub fn repairs_open(common: &Path) -> Vec<String> {
    l7r_shared::builder_queue::repairs::open(common)
        .into_iter()
        .map(|r| r.id)
        .collect()
}

#[cfg(test)]
mod tests;
