// A BRIEF OF THE RUNNER'S REFUSED, AND FOR HOW LONG: the runner tries a refused run-list task again itself within a minute
// ([`super::held_back`]), so one refusal asks nothing of the session, and each wake makes the session read its whole context
// again. A refusal is said only once the same task has been refused for longer than [`FREE_S`], both by the lane's line of it and
// by the watchdog's finding of the free tree it leaves (`karo_gate_lane_watch`'s `watchdog::pick`). The lane's line comes at once
// for a refusal that waiting does not clear ([`STANDS`]), and for a launch that started no builder ([`super::launch`]).

use std::path::Path;

use karo_lane::pool_hold::run::Run;
use serde_json::Value;

use super::{DISPATCHED, REFUSED};
use crate::moves;

// GUESS knob (`LANE_RUN_FREE_S`): how long the runner has to fill a free tree, or to start a task it was refused, before the
// session is told. Of a week's 844 gaps between two builders in one tree the median was 267 s and 64% had ended by ten minutes,
// the rest mostly with nothing to hand out; and of the 94 wakes naming a pick that week, 85 were followed by a tree taken within
// ten minutes, so they told the session nothing it had to act on.
// PROCESS: GUESS
pub const FREE_S: f64 = 600.0;
// The knob's variable.
pub const FREE_KNOB: &str = "LANE_RUN_FREE_S";
// The field of a [`REFUSED`] move whose refusal the lane has said, for standing past [`FREE_S`].
pub const TOLD: &str = "told";
// The field of a [`REFUSED`] move whose refusal no time clears (`karo_lane_facts::builder_brief::stands`).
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
            let at = l["utc"].as_str().and_then(karo_os::iso::parse);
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

// The minutes the task `name` has been refused under the run list set at `run` as of `now`, where the lane owes its line of it
// ([`overdue`]). The bound comes from `env`; there is none where the refusal `stands`, since waiting does not clear it and its
// first is said at once.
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
    let clock = karo_os::iso::parse(now).unwrap_or(0.0);
    let before = standing(&crate::log::read(common), run, &|n| n == name);
    // a first refusal has stood no time
    let first = Standing {
        since: clock,
        said: String::new(),
        told: false,
    };
    overdue(Some(&before.unwrap_or(first)), clock, bound)
}

// The minutes the refusals `s` have stood at `now` where the lane owes its line of them: they are past `bound` and not said yet.
#[must_use]
pub fn overdue(s: Option<&Standing>, now: f64, bound: f64) -> Option<f64> {
    s.filter(|s| !s.told && now - s.since >= bound)
        .map(|s| ((now - s.since) / 60.0).floor())
}

// The run the runner hands out itself, a list or the stand-in for one: the `run-dispatch` knob is `runner` and the runner that starts the
// builders is alive or being restarted. None where the session hands the work out.
#[must_use]
pub fn hands_out(common: &Path) -> Option<Run> {
    let serves =
        karo_lane::tiers::run_dispatches(common) && karo_lane::lane_wake::dispatcher_lives(common);
    serves.then(|| karo_lane::pool_hold::run::dispatching(common))?
}

// Whether a brief of the runner's is under way at `now`: a briefing lock (`builder_brief::run_held`, a task's or a repair's turn)
// that another process holds and that was stamped within `bound`. One stamped earlier is a brief that hangs and fills no tree.
// The lock is asked only of files stamped that recently, because a lock file stays for each task ever briefed and there are
// hundreds.
#[must_use]
pub fn briefing(common: &Path, now: f64, bound: f64) -> bool {
    let any = karo_gate_task_base::run_held::briefing_path(common, "", "");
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
            fresh && karo_lane::lane_wake::briefing::held(&e.path())
        })
}

#[cfg(test)]
mod tests;
