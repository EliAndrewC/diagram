// THE LANE'S WATCHDOG WATCHED FROM OUTSIDE EVERY SESSION (502 T36; the GM, 2026-12-22: "surely that should be something that, like,
// fires an alarm"). `make watchdog` tells the coordinating session that the lane is stuck, and only that session starts it: down from
// 2026-12-21T13:35Z to 2026-12-22T18:25Z, it told nobody that a check ran past 100 minutes, and nothing told anybody it was down.
// This loop outlives every session, so each pass asks whether the watchdog runs (`l7r_lane::lane_wake::watchdog::down`). Down over ten
// minutes while a runner of the lane lives, it is
// - STARTED, a stand-in that watches till a session's own takes over, at every pass that finds it down - never over a `make
//   watchdog-stop` that stands, whose line names the stop and its time;
// - SAID, once and then hourly: an `owed` line of the lane's log, which the coordinator's next prompt or watchdog shows, and this
//   loop's own log. The status line shows it from the same reading.
// GUARD_EDIT_OK: 502 T36 - adding an operation: the lane's watchdog started and its being down said from outside every session

use std::path::Path;
use std::process::{Command, Stdio};

use serde_json::json;

use super::{whole, Paths};
use l7r_base::layout::{common_dir, Layout};
use l7r_lane::lane_wake::{lock_held, watchdog, WATCHDOG_LOCK};

// The variables of the session whose prompt started this loop, taken off the stand-in: it is no session's.
const SESSIONS: [&str; 3] = [
    "CLAUDE_CODE_SESSION_ID",
    "CLAUDE_CODE_CHILD_SESSION",
    l7r_lane::lane_wake::agent::ENV,
];

// The stand-in started in the coordinator's tree, detached; whether it could be.
fn start(p: &Paths, common: &Path) -> bool {
    let tree = Layout::from_common(common).coordinator();
    let own = tree.join("scripts/gates/l7r-gate.sh");
    let gate = p.lane_gate.as_deref().unwrap_or(&own);
    let mut c = Command::new("setsid");
    c.arg("-f")
        .arg(gate)
        .args(["lane", "watchdog"])
        .current_dir(&tree)
        // develop's shared tools, no build: from 3:52 PM ET on 2026-12-23 each turn's start stood in line for a compile of the
        // tree's own tools, and the GM's status line read "watchdog down"
        .env("L7R_GATE_TOOLS", "1")
        .env("L7R_GATE_STALE_OK", "1")
        .env(watchdog::UNATTENDED_VAR, "1")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    for v in SESSIONS {
        c.env_remove(v);
    }
    gate.is_file() && c.status().is_ok_and(|s| s.success())
}

// What is said of a watchdog down `d` at `now`, and the stand-in started where no stop stands; a dry pass starts none.
fn act(p: &Paths, common: &Path, now: f64, d: &watchdog::Down) -> String {
    let minutes = whole(now - d.since) / 60;
    let utc = |t: f64| l7r_base::iso::utc(whole(t));
    if let Some((why, at)) = &d.stop {
        return format!(
            "the lane's watchdog has been down {minutes} minutes while the lane runs: make watchdog-stop stopped it at {} ({why}) - \
             nothing is started over a stop; make watchdog lifts it",
            utc(*at)
        );
    }
    let last = utc(d.since);
    if p.dry {
        return format!(
            "would start the lane's watchdog, down {minutes} min (last seen up {last})"
        );
    }
    let done = if start(p, common) {
        "a stand-in is started, its findings said at your prompts; the next turn end starts your own"
    } else {
        "no stand-in could be started: run make watchdog in the background"
    };
    format!("the lane's watchdog was down {minutes} minutes while the lane ran (last seen up {last}) - {done}")
}

// The pass's line on the lane's watchdog, where it is down and that is due to be said.
pub(super) fn line(p: &Paths, now: f64) -> Option<String> {
    let common = common_dir(&p.mirror)?;
    if !l7r_base::names::lane_dir(&common).is_dir() {
        return None;
    }
    let (up, said) = watchdog::seen(&common);
    if lock_held(&common, WATCHDOG_LOCK) {
        if !p.dry {
            watchdog::see(&common, Some(now), said);
        }
        return None;
    }
    let down = watchdog::down(&common, now, p.caps.as_deref())?;
    let line = act(p, &common, now, &down);
    if p.dry {
        return Some(line);
    }
    if said.is_some_and(|t| now - t < watchdog::AGAIN_S) {
        return None;
    }
    let owed = json!({"line": format!("lane: {line}")});
    let at = l7r_base::iso::utc(whole(now));
    // said only once it is on the log: a line that could not be written is tried again at the next pass
    if l7r_lane::lane_log::write::append(&common, &at, "owed", &owed).is_ok() {
        watchdog::see(&common, up, Some(now));
    }
    Some(format!("{at} {line}"))
}

#[cfg(test)]
mod tests;
