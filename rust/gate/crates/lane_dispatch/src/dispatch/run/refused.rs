// A BRIEF OF THE RUNNER'S REFUSED, AND FOR HOW LONG (497 T16): the runner tries a refused run-list task again itself within a minute
// ([`super::held_back`]), so one refusal asks nothing of the session. It is said - the lane's line of it, and the watchdog's finding
// of the free tree it leaves (`l7r_gate_lane_watch`'s `watchdog::pick`) - only once the same task has been refused past
// [`FREE_S`]. WHY: on 2026-12-19 from about 19:46Z to 20:10Z the watchdog woke the session for 495 T40, 495 T41, 497 T08 and 489
// T66, each a task the runner was briefing or briefed within about two minutes, held only by its tree's ending builder; each wake
// re-reads the session's whole context.

use std::path::Path;

use l7r_lane::pool_hold::run::Run;
use serde_json::Value;

use super::{DISPATCHED, REFUSED};
use crate::moves;

// GUESS knob (`LANE_RUN_FREE_S`, 497 T16): how long the runner has to fill a free tree, or to start a task it was refused, before
// the session is told. Ten minutes, read from how long a builder's tree stood free between two builders from 2026-12-13T08:20Z to
// 2026-12-20T08:20Z (`builder-pool.log`, each `release` to the same tree's next `take`): 844 gaps, the median 267 s, 538 of them
// (64%) ended by ten minutes, the rest mostly with nothing to hand out; and of that week's 94 wakes naming a pick, 85 were
// followed by a tree taken within ten minutes.
// PROCESS: GUESS
pub const FREE_S: f64 = 600.0;
// The knob's variable.
pub const FREE_KNOB: &str = "LANE_RUN_FREE_S";
// The field of a [`REFUSED`] move whose refusal the lane said for standing past [`FREE_S`].
pub const TOLD: &str = "told";
// The field of a [`REFUSED`] move whose refusal no time clears (499 T17, `l7r_lane::builder_brief::stands`).
pub const STANDS: &str = "stands";

// A task's refusals since the runner last started a builder for it.
#[derive(Debug, Clone, PartialEq)]
pub struct Standing {
    // The first one's time, epoch seconds.
    pub since: f64,
    // What the last one said.
    pub said: String,
    // Whether the lane has said it for standing past the bound.
    pub told: bool,
}

// The refusals of the tasks `ours` takes by name in the lane's `lines` under the run list set at `run`, since the last builder
// started for one; none where none stands.
#[must_use]
pub fn standing(lines: &[Value], run: &str, ours: &dyn Fn(&str) -> bool) -> Option<Standing> {
    let mut out: Option<Standing> = None;
    let moved = lines.iter().filter(|l| {
        l["event"] == moves::MOVE && l["run"] == run && l["task"].as_str().is_some_and(ours)
    });
    for l in moved {
        if l["move"] == DISPATCHED {
            out = None;
        } else if l["move"] == REFUSED {
            let at = l["utc"].as_str().and_then(l7r_base::iso::parse);
            let s = out.get_or_insert_with(|| Standing {
                since: at.unwrap_or(0.0),
                said: String::new(),
                told: false,
            });
            l["said"]
                .as_str()
                .unwrap_or_default()
                .clone_into(&mut s.said);
            s.told |= l[TOLD] == true;
        }
    }
    out
}

// The minutes the task `name` has been refused under the run list set at `run` as of `now`, where the lane's line of it is owed
// ([`overdue`]); the bound from `env`, none where the refusal `stands` (499 T17: no wait clears it, so its first is said).
#[must_use]
pub fn minutes_owed(
    common: &Path,
    env: &dyn Fn(&str) -> Option<String>,
    now: &str,
    (run, name): (&str, &str),
    stands: bool,
) -> Option<f64> {
    let bound = if stands {
        0.0
    } else {
        crate::locks::knob(env, FREE_KNOB, FREE_S).unwrap_or(FREE_S)
    };
    let clock = l7r_base::iso::parse(now).unwrap_or(0.0);
    let before = standing(&crate::log::read(common), run, &|n| n == name);
    // a first refusal has stood no time
    let first = Standing {
        since: clock,
        said: String::new(),
        told: false,
    };
    overdue(Some(&before.unwrap_or(first)), clock, bound)
}

// The minutes the refusals `s` have stood at `now` where they are owed the lane's line: past `bound` and not said yet.
#[must_use]
pub fn overdue(s: Option<&Standing>, now: f64, bound: f64) -> Option<f64> {
    s.filter(|s| !s.told && now - s.since >= bound)
        .map(|s| ((now - s.since) / 60.0).floor())
}

// The run list the lane's runner hands out itself: the `run-dispatch` knob `runner`, the runner alive or its supervisor restarting
// it, a list standing; none where the session hands the work out.
#[must_use]
pub fn hands_out(common: &Path) -> Option<Run> {
    let serves =
        l7r_lane::tiers::run_dispatches(common) && l7r_lane::lane_wake::runner_or_restart(common);
    serves.then(|| l7r_lane::pool_hold::run::read(common))?
}

// Whether a brief of the runner's is under way at `now`: a briefing lock (`builder_brief::run_held`, a task's or a repair's turn)
// held by another process and stamped within `bound` - one older is a brief that hangs, and filling no tree. Asked only of the
// stamped files that fresh, since a lock file stays for each task ever briefed (494 on 2026-12-20).
#[must_use]
pub fn briefing(common: &Path, now: f64, bound: f64) -> bool {
    let any = l7r_gate_task_base::run_held::briefing_path(common, "", "");
    let dir = any.parent().unwrap_or(common);
    std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .any(|e| {
            let fresh = e.metadata().is_ok_and(|m| {
                let at = m
                    .modified()
                    .ok()
                    .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok());
                m.len() > 0 && at.is_some_and(|t| now - t.as_secs_f64() < bound)
            });
            fresh && l7r_lane::lane_wake::briefing::held(&e.path())
        })
}

#[cfg(test)]
mod tests;
