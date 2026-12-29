// PROCESS: LANE_AGENT_ENDED_BY_RUNNER.silent_ended
// THE RUNNER ENDS A SILENT BUILDER AND BRIEFS ITS WORK AGAIN: a `claude -p` that cannot reach its API, as in a DNS outage,
// retries in silence and never ends. The runner otherwise learns of a builder by its end alone, so such a builder would hold its
// tree for hours. This runs on the runner's thread of the ends (`crate::moves::ended`).
//
// A builder the runner started, for the run list or for a batch's fix-up, is silent when it lives but its transcript has not been
// written for longer than the bound (`karo_lane::lane_wake::silent`, `LANE_RUN_SILENT_S`). [`MAKING_S`] is added while a `make`
// runs under it and [`HANDING_IN_S`] while a hand-in does; both are bounded, so that a hand-in hung on the outage is ended too.
// `super::reap::Sweep::end` ends it (TERM, then KILL a minute later), with [`SILENT`] as the `why` of its `reap` move.
//
// Its work is then briefed again in the tree it held, its edits kept there:
//
// - A run-list builder's task by `super::run::ended`, as after any end that owes something (`run/resume.rs`, bounded by its
//   `RESUMES`); its end's line says [`ENDED_SILENT`].
// - A fix-up builder's repair on its `owed` line as it stands, by the brief its `dispatch` move recorded ([`restart_fixups`]),
//   for at most [`RESTARTS`] such ends a batch. Past them its end wakes the session, as an end with nothing handed in does.

use std::path::Path;

use karo_lane::lane_wake::agent::{LOG, MOVED, PID};
use karo_lane::lane_wake::silent::{silent, MAKING_S};
use serde_json::{json, Value};

use super::builder::{descendants, handing_in, making, FIELD};
use super::reap::{Sweep, REAP};
use crate::{log, moves};

// The `why` of the `reap` move of a builder whose transcript stood silent.
pub const SILENT: &str = "its transcript stood silent";
// The words a run-list builder's end line adds where the runner ended it for its silence (`super::run::ended`).
pub const ENDED_SILENT: &str = "its transcript stood silent past its bound and the runner ended it";
// GUESS knob: how many silent ends of one batch's fix-up builders are answered with a new brief. An outage longer than three
// bounds, half an hour, is the session's to see.
// PROCESS: LANE_AGENT_ENDED_BY_RUNNER.silent_work_briefed_again
pub const RESTARTS: usize = 2;
// The field of a fix-up builder's `dispatch` move holding the brief that started it.
pub const BRIEF: &str = "brief";
// GUESS knob: the seconds added to the bound while a hand-in (`make builder-done`) runs under the builder. Its apply, first pass
// and commit write no transcript, and a builder ended in the middle of them leaves its tree half handed in. Half an hour is three
// times the ten minutes a guard lets a builder's foreground `make` run, and it is bounded so that a hand-in hung on an outage is
// still ended.
// PROCESS: LANE_AGENT_ENDED_BY_RUNNER.silent_ended
pub const HANDING_IN_S: f64 = 1800.0;

// The seconds a silent builder's bound grows by for what runs under it (`below`, processes in `proc`).
#[must_use]
pub fn extra(proc: &Path, below: &[u32]) -> f64 {
    if handing_in(proc, below) {
        HANDING_IN_S
    } else if making(proc, below).is_some() {
        MAKING_S
    } else {
        0.0
    }
}

// Ends each silent builder of the lane under `common` at `now`, one `reap` move logged for each signal sent; the move lines
// written. `proc` is the `/proc` read, `home` where the transcripts are and `bound` the seconds of silence.
#[must_use]
pub fn reap(common: &Path, now: &str, proc: &Path, home: &Path, bound: f64) -> Vec<Value> {
    let Some(clock) = karo_os::iso::parse(now) else {
        return Vec::new();
    };
    let lines = log::read(common);
    let reaped: Vec<&Value> = lines
        .iter()
        .filter(|l| l["event"] == moves::MOVE && l["move"] == REAP)
        .collect();
    let mut made = Vec::new();
    let formed = karo_lane::lane_log::batches(&lines);
    for s in silent((&lines, &formed), proc, home, clock, bound) {
        let b = &s.builder;
        let grace = bound + extra(proc, &descendants(proc, b.pid));
        let sweep = Sweep {
            common,
            now,
            clock,
            proc,
            grace,
            reaped: &reaped,
        };
        let key = b
            .batch
            .as_deref()
            .map_or(("agent_log", b.agent_log.as_str()), |id| ("batch", id));
        made.extend(sweep.end(b.pid, (s.since, SILENT), &b.agent_log, key));
    }
    made
}

// Whether `lines` hold a [`SILENT`] reap of the builder whose output is `out`.
#[must_use]
pub fn reaped_silent(lines: &[Value], out: &str) -> bool {
    lines.iter().any(|l| {
        l["event"] == moves::MOVE && l["move"] == REAP && l["why"] == SILENT && l[LOG] == out
    })
}

// Starts again each stranded fix-up builder (`super::builder::stranded`: it ended with nothing at its batch's ref) that was ended
// for its silence, on its `owed` line as it stands and in the tree it held (`super::builder::owe_with`), the line saying why. It
// does so for at most [`RESTARTS`] such ends a batch, and only where the move that started the builder records its brief; the
// rest are left to `super::builder::wake`. One whose light builder gave the repair back (`super::run::steps::given_back`) is started
// again the same way, in a Rust tree, at `now`. The `owed` lines written.
// PROCESS: LANE_AGENT_ENDED_BY_RUNNER.silent_work_briefed_again
#[must_use]
pub fn restart_fixups(
    common: &Path,
    env: &dyn Fn(&str) -> Option<String>,
    now: &str,
    proc: &Path,
) -> Vec<Value> {
    let lines = log::read(common);
    let mut made = Vec::new();
    for x in super::builder::stranded(common, proc) {
        let out = x[LOG].as_str().unwrap_or_default();
        let batch = x["batch"].as_str().unwrap_or_default();
        let repair = x["repair"].as_str().unwrap_or_default();
        let ends = lines
            .iter()
            .filter(|l| {
                l["event"] == moves::MOVE
                    && l["move"] == REAP
                    && l["why"] == SILENT
                    && l["signal"] == "TERM"
                    && l["batch"] == batch
            })
            .count();
        let brief = lines
            .iter()
            .rev()
            .find(|l| l["event"] == moves::MOVE && l["move"] == super::DISPATCH && l[LOG] == out)
            .and_then(|l| l[BRIEF].as_str());
        let Some(brief) = brief else {
            continue;
        };
        let silent = reaped_silent(&lines, out) && ends <= RESTARTS;
        if !silent && !super::run::steps::given_back(common, env, now, &x) {
            continue;
        }
        // the line is a log line, so an object; its own stamp and event and the ended builder's fields are taken out, since it is
        // written again for a new one
        let mut m = x.as_object().cloned().unwrap_or_default();
        for k in ["utc", "event", MOVED, PID, LOG, FIELD] {
            m.remove(k);
        }
        let said = m.get("line").and_then(Value::as_str).unwrap_or_default();
        let how = if silent {
            format!("wrote no transcript past its bound and the runner ended it ({}; silent end {ends} of {RESTARTS}): briefed again in its tree, its edits kept", super::outputs(out))
        } else {
            format!("was a light one and gave its work to a Rust builder ({}): briefed again in a Rust tree", super::outputs(out))
        };
        let line = format!("lane: the runner's fix-up builder of {batch} {how} - {said}");
        m.insert("line".to_owned(), json!(line));
        let fields = Value::Object(m);
        if super::builder::owe_with(common, env, (batch, repair), brief, fields).is_ok() {
            made.extend(
                log::read(common)
                    .iter()
                    .rev()
                    .find(|l| l["event"] == "owed" && l["batch"] == batch)
                    .cloned(),
            );
        }
    }
    made
}

#[cfg(test)]
mod tests;
