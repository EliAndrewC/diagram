// `make lane-stop [NOW=1] [TIER=lane|check]`: both runners' stops, the lane's first and then the correctness tier's, or the one `TIER=`
// names; then one closing line naming what became of each, printed last.
//
// ONE RUNNER WHERE TOLD. Each runner is a process of its own with its own supervisor, tree and open work, so `TIER=` stops one and leaves
// the other's check or batch in flight untouched. `NOW=1` throws away what is in flight, so with no runner named it stops nothing while
// either lives: it says what each would lose ([`in_flight`]) and asks for the one. Without `NOW=1` both end after what they have in flight
// and lose nothing, so none need be named.
//
// THE CLOSING LINE CARRIES BOTH HALVES because the command is often read through `tail -1`. A last line of the correctness tier's alone
// hides what became of the lane's runner, and reads as if it had been left running. A runner that was not running names its own last `stop`
// line, whose `why` says how it ended.

use std::fmt::Write as _;
use std::path::Path;

use karo_gate_core::Reply;
use serde_json::Value;

use crate::log;
use crate::runner;
use crate::segment::in_flight;
use crate::supervised::Which;

// The longest part of a `stop` line's `why` the closing line quotes (an error's why runs to hundreds of characters).
const WHY_CHARS: usize = 80;

const BOTH: [Which; 2] = [Which::Lane, Which::Check];

// PROCESS: LANE_STOPPED_BY_COMMAND.tier_named
// `NOW=1`: the runner `one` names ended at once. With none named it is refused, nothing signalled, over what each would lose at `at`
// (seconds since the epoch) while either runner's lock is held; with neither running there is nothing to choose, and [`stop`] says so.
pub(super) fn now(common: &Path, one: Option<Which>, wait_s: f64, at: f64) -> Reply {
    if one.is_some()
        || !BOTH
            .iter()
            .any(|w| crate::locks::held_at(&w.runner_lock(common)))
    {
        return stop(common, true, one, wait_s);
    }
    let loss = |w: Which| {
        let lock = w.runner_lock(common);
        match (w, crate::locks::held_at(&lock)) {
            (_, false) => "not running, nothing to lose".to_owned(),
            (Which::Lane, true) => in_flight::validation(common, at),
            (Which::Check, true) => in_flight::promotion(common, at),
        }
    };
    Reply {
        stdout: String::new(),
        stderr: format!(
            "lane-stop: nothing stopped - NOW=1 ends one runner, and TIER= names it. What each would lose:\n  TIER=lane, validation: {}\n  TIER=check, promotion: {}\nRun: make lane-stop NOW=1 TIER=lane, or make lane-stop NOW=1 TIER=check\n",
            loss(Which::Lane),
            loss(Which::Check)
        ),
        code: 2,
    }
}

// PROCESS: LANE_STOPPED_BY_COMMAND.stopped_by_command
// PROCESS: LANE_STOPPED_BY_COMMAND.outcome_said_last
// Both runners, or the one `one` names, stopped (`now`: its group ended at once; otherwise asked to end after its batch or snapshot in
// flight, waited for `wait_s`): each one's own lines, then the closing line.
pub(super) fn stop(common: &Path, now: bool, one: Option<Which>, wait_s: f64) -> Reply {
    let mut all = Reply {
        stdout: String::new(),
        stderr: String::new(),
        code: 0,
    };
    let mut said: Vec<String> = Vec::new();
    for w in BOTH {
        let lock = w.runner_lock(common);
        let was = karo_lane_facts::runner::holder_at(&lock);
        if one.is_some_and(|o| o != w) {
            if let Some(pid) = was {
                said.push(format!("{} left running (pid {pid})", w.said()));
            }
            continue;
        }
        let (done, in_flight) = match w {
            Which::Lane => (runner::stop(common, now, wait_s), "batch"),
            Which::Check => (runner::check::stop(common, now, wait_s), "snapshot"),
        };
        all.stdout += &done.stdout;
        all.stderr += &done.stderr;
        all.code = all.code.max(done.code);
        let held = crate::locks::held_at(&lock);
        let last = last_stop(common, w == Which::Check);
        said.push(format!(
            "{} {}",
            w.said(),
            outcome(was, held, now, in_flight, &last)
        ));
    }
    let _ = writeln!(all.stdout, "lane-stop: {}", said.join("; "));
    all
}

// PROCESS: LANE_STOPPED_BY_COMMAND.outcome_said_last
// What became of one runner: `was` its pid before the stop, `held` its lock after it, `in_flight` what it finishes first
// without `now`, `last` its last `stop` line's words where it was not running.
fn outcome(was: Option<u32>, held: bool, now: bool, in_flight: &str, last: &str) -> String {
    match (was, held) {
        (Some(pid), false) => format!("stopped (pid {pid})"),
        (Some(pid), true) if now => {
            format!("(pid {pid}) still holds its lock after TERM and KILL - see make lane")
        }
        (Some(pid), true) => {
            format!("(pid {pid}) is asked to stop and ends after its {in_flight} in flight")
        }
        (None, true) => {
            "holds its lock with no pid written yet (it is starting) - run make lane-stop again"
                .to_owned()
        }
        (None, false) => format!("was not running{last}"),
    }
}

// PROCESS: LANE_STOPPED_BY_COMMAND.outcome_said_last
// `" (its last stop <utc>: <why>)"` from the lane's log - the correctness tier's (`"tier": "check"`) where `tier`, else the
// lane runner's - or nothing where the log has none.
fn last_stop(common: &Path, tier: bool) -> String {
    log::read(common)
        .iter()
        .rev()
        .find(|l| l["event"] == "stop" && (l["tier"] == "check") == tier)
        .map_or_else(String::new, |l| {
            let why = l["why"].as_str().unwrap_or("");
            let cut: String = why.chars().take(WHY_CHARS).collect();
            let more = if cut.len() < why.len() { "..." } else { "" };
            format!(" (its last stop {}: {cut}{more})", text(&l["utc"]))
        })
}

fn text(v: &Value) -> &str {
    v.as_str().unwrap_or("?")
}

#[cfg(test)]
pub(super) mod tests;
