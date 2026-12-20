// A DELIBERATE STOP (477 T750; the GM 2026-12-17 ~16:2xZ: "the stop hook itself does not have a way to detect the difference
// between something that has been deliberately stopped for a reason and is currently stopped correctly, versus something that is
// not functioning"): a recorded `make lane-hold` (`crate::lane_hold`, `l7r-lane/hold.json`) is a stop someone chose, its reason and
// time on record, and it stops every runner (the lane crate's `hold.rs`). While one stands the lane's work not moving is the hold
// working, not a stall: the pool-idle Stop's stall holds (`Lane::Stalled`, `Lane::Held`) are not asked over it, the watchdog finds
// no stall, and the wait's heartbeat and the frozen tier's line are written as lines that owe nothing ([`held`]). What the hold did
// not stop still stands: an owed review dispatch and the owed list's wake source. A pool pause is no deliberate stop of the LANE -
// it stops handouts, not the lane (`COORDINATOR_KEPT_AWAKE.pause_holds_wake`, the GM 2026-12-13: "Stop assigning new tasks to
// builders ... while the in-progress stuff promotes and validates its way to main") - so it silences none of this.
//
// THE STALE-HOLD RULE GIVES WAY TO A REMINDER, SAID ONCE ([`remind_once`], `LANE_HOLD_RELEASED` as amended by 477 T750): a hold past
// [`REMIND_S`], or with hand-ins waiting under it past `LANE_HOLD_STALE_S`, holds the coordinator's Stop ONCE with the hold's line
// and its release command, never every Stop with an escape demanded. WHY: on 2026-12-17, the lane held for the GM's wind-down,
// `Lane::Stalled` held every Stop ("the lane has stalled ... start the watchdog") beside the hold's own HELD line; the stale-hold
// rule's `LANE_HOLD_OK` had been written 118 times from 2026-11-27 to 2026-12-12 (`make guard-log`'s counts,
// `docs/process/COORDINATOR_KEPT_AWAKE/measurements/results/2026-12-12T14-52-43Z/counts.tsv`).
// GUARD_EDIT_OK: feature 477 T750 - adding an operation, a recorded lane hold read as a deliberate stop
// PROCESS: `COORDINATOR_KEPT_AWAKE.deliberate_stop`
// PROCESS: `LANE_HOLD_RELEASED`

use std::path::{Path, PathBuf};

use serde_json::json;

use crate::lane_hold::Standing;
use l7r_base::names::lane_dir;

// GUESS knob (`DELIBERATE_STOP_REMIND_S`, 477 T750): how old a hold grows before the Stop is held once with a reminder. Two hours:
// a hand landing's hold ends with its one gate run, and the gate's own attempts ran 0.3 to 28.5 minutes on 2026-11-28 (the lane's
// `run` lines, as `lane_hold::STALE_S`'s doc records them), so a hold standing past it is more likely forgotten than in use; no
// record states the figure, a knob to move.
// PROCESS: GUESS
// PROCESS: `LANE_HOLD_RELEASED.standing_bound`
pub const REMIND_S: f64 = 2.0 * 60.0 * 60.0;
// The knob's variable.
pub const REMIND_KNOB: &str = "DELIBERATE_STOP_REMIND_S";
// The file that records the reminder said, in the lane's directory: the hold's key, so each hold is reminded once.
pub const REMINDED: &str = "deliberate-reminded.json";

// Whether a deliberate stop stands under the git common directory `common`: a recorded lane hold, as every reader reads one (a
// file that does not parse is a hold all the same, `lane_hold::read`).
#[must_use]
pub fn held(common: &Path) -> bool {
    crate::lane_hold::read(common).is_some()
}

// The ONE line a passing Stop prints while the hold `s` stands, its release command under `clone`.
#[must_use]
pub fn line(s: &Standing, clone: &Path) -> String {
    format!(
        "a deliberate stop: {} - the lane resting under it is no stall, so no watchdog or escape is asked for it",
        s.line(clone)
    )
}

// Whether the hold `s` is owed its reminder: `bound` seconds old or of no readable age, or - where `stale` gives the stale-hold
// bound (`LANE_HOLD_STALE_S`, none under a pool pause, which silences that rule) - hand-ins waiting under it past that bound.
// PROCESS: `LANE_HOLD_RELEASED.stale_bound`
// PROCESS: `LANE_HOLD_RELEASED.standing_bound`
#[must_use]
pub fn due(s: &Standing, bound: f64, stale: Option<f64>) -> bool {
    s.age_s.is_none_or(|a| a >= bound) || stale.is_some_and(|b| s.stale(b))
}

// The reminder file's path under the git common directory `common`.
#[must_use]
pub fn reminded_path(common: &Path) -> PathBuf {
    lane_dir(common).join(REMINDED)
}

// The bound: `DELIBERATE_STOP_REMIND_S` from `env`, else [`REMIND_S`]; a value that is no number is the default's.
// PROCESS: `LANE_HOLD_RELEASED.standing_bound`
#[must_use]
pub fn bound(env: &dyn Fn(&str) -> Option<String>) -> f64 {
    env(REMIND_KNOB)
        .and_then(|v| v.trim().parse().ok())
        .unwrap_or(REMIND_S)
}

// The reminder of the hold `s` under `common`, once: where it is `due` and its key (when it was placed) is not the one recorded,
// the key recorded and the reminder (its release command under `clone`) returned; none otherwise. A record that cannot be written
// gives the reminder all the same.
// PROCESS: `LANE_HOLD_RELEASED.reminded_once`
#[must_use]
pub fn remind_once(common: &Path, clone: &Path, s: &Standing, due: bool) -> Option<String> {
    let file = reminded_path(common);
    let key = format!("hold@{}", s.hold.utc);
    let said = std::fs::read_to_string(&file)
        .ok()
        .and_then(|t| serde_json::from_str::<serde_json::Value>(&t).ok())
        .is_some_and(|v| v["key"] == key.as_str());
    if said || !due {
        return None;
    }
    let _ = std::fs::create_dir_all(lane_dir(common))
        .and_then(|()| std::fs::write(&file, json!({"key": key}).to_string() + "\n"));
    Some(format!(
        "a deliberate stop has stood past its reminder bound: {}. Said once: if it is over, release it; if not, end the turn again\n",
        s.line(clone)
    ))
}

#[cfg(test)]
mod tests;
