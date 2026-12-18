// `make lane-stop [NOW=1]` (feature 461 T12, T135; 464 T58): both runners' stops - the lane's first, then the correctness tier's -
// and ONE closing line naming what became of each, printed LAST.
//
// Why the closing line (464 T58): every "lane-stop left the lane's runner running" report (2026-11-29 10:37Z and 19:53Z,
// 2026-11-30 04:38Z) was read through `make lane-stop 2>&1 | tail -1`, and the last line was the correctness tier's alone. The
// lane's line before it said `lane: no runner` twice - its runner had already stopped on its own error (09:52Z, 04:33Z; the next
// `make lane-start` took the free lock with a new pid) - and once its runner WAS stopped (the log's `stop` line, 19:53:30Z, pid
// 3229149). `holder()` found every live runner; the output hid the lane's half. So the last line carries both halves, and a
// runner that was not running names its own last `stop` line, whose `why` says how it ended.

use std::path::Path;

use l7r_gate_core::Reply;
use serde_json::Value;

use crate::log;
use crate::runner;

// The longest part of a `stop` line's `why` the closing line quotes (an error's why runs to hundreds of characters).
const WHY_CHARS: usize = 80;

// Both runners stopped (`now`: their groups ended at once; otherwise each asked to end after its batch or snapshot in flight,
// waited for `wait_s`), each one's lines as before, then the closing line.
pub(super) fn both(common: &Path, now: bool, wait_s: f64) -> Reply {
    let lane_was = crate::locks::holder(common);
    let lane = runner::stop(common, now, wait_s);
    let lane_said = outcome(
        lane_was,
        crate::locks::held(common),
        now,
        "batch",
        &last_stop(common, false),
    );
    let check_lock = crate::check_lock::lock_path(common);
    let check_was = crate::check_lock::holder(common);
    let check = runner::check::stop(common, now, wait_s);
    let check_said = outcome(
        check_was,
        crate::locks::held_at(&check_lock),
        now,
        "snapshot",
        &last_stop(common, true),
    );
    Reply {
        stdout: format!(
            "{}{}lane-stop: the lane's runner {lane_said}; the correctness tier's runner {check_said}\n",
            lane.stdout, check.stdout
        ),
        stderr: lane.stderr + &check.stderr,
        code: lane.code.max(check.code),
    }
}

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
mod tests;
