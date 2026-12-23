// PROCESS: `COORDINATOR_KEPT_AWAKE.deliberate_stop`
// PROCESS: `LANE_HOLD_RELEASED`
//
// A DELIBERATE STOP AT THE COORDINATOR'S STOP (477 T750; `l7r_lane::deliberate`): a recorded `make lane-hold` standing under the
// coordinator's clone is a stop someone chose, and it stops every runner. While it stands the lane rule's stall holds
// (`Lane::Stalled`, `Lane::Held`) are not asked - no watchdog and no `LANE_WAIT_OK` asked of the lane resting - and a passing Stop
// prints the hold's one line; the owed dispatch and the owed list's wake source still hold, the hold having stopped neither. The
// stale-hold rule (461 T152, `LANE_HOLD_RELEASED`) gives way to a reminder said ONCE a hold: past `DELIBERATE_STOP_REMIND_S`, or
// with hand-ins waiting past `LANE_HOLD_STALE_S` (not read under a pool pause, which silences that rule, 468 T140), the Stop is
// held once with the hold's line and its release command, and no `LANE_HOLD_OK` is asked. A pool pause alone silences nothing
// here (`COORDINATOR_KEPT_AWAKE.pause_holds_wake`). A subagent's Stop reads none. WHY: on 2026-12-17 the lane HELD for the GM's
// wind-down, `Lane::Stalled` held every Stop and asked `LANE_WAIT_OK` each turn (the GM: "the stop hook itself does not have a
// way to detect the difference between something that has been deliberately stopped for a reason ... versus something that is not
// functioning").
// GUARD_EDIT_OK: feature 477 T750 - adding an operation, a recorded hold read as a deliberate stop

use std::path::Path;

use serde_json::Value;

use l7r_base::builder_pool;
use l7r_base::state::field;
use l7r_lane::deliberate;
use l7r_lane::lane_hold::{self, Standing};
use l7r_lane::lane_wake::Reading;

// The hold standing under the coordinator's `clone` at `now`, from the Stop's one reading `read`; none for a subagent (its `input`
// carries an `agent_id`), with no clone, or with no hold.
pub(super) fn read(
    input: &Value,
    clone: Option<&Path>,
    read: Option<&Reading>,
    now: f64,
) -> Option<Standing> {
    clone.filter(|_| field(input, "agent_id").is_empty())?;
    lane_hold::standing_in(read?, now)
}

// Whether the session standing in the tree `here` is the coordinator's under the git common directory `common`: where the pool
// names the coordinator's tree, `here` is that tree; a pool naming none keeps every session's Stop as it was. The session's clone
// cannot tell it, as in the develop branch layout it answers the coordinator's tree from every tree (495 T75).
// GUARD_EDIT_OK: feature 495 T75 - fixing a guard that fires on wrong work: the reminder read for the coordinator's tree alone
// PROCESS: `LANE_HOLD_RELEASED.reminded_once`
pub(super) fn coordinators(common: &Path, here: Option<&Path>) -> bool {
    let real = |p: &Path| p.canonicalize().unwrap_or_else(|_| p.to_path_buf());
    builder_pool::read_all(common)
        .iter()
        .find(|t| t.coordinator())
        .is_none_or(|c| here.is_some_and(|h| real(h) == real(&c.tree)))
}

// The reminder of the hold `s` under `clone` (its git common directory `common`), once it is due, to the session standing in `here`
// where it is the coordinator's ([`coordinators`]), so no other session is held or uses it up: `stale` the stale-hold bound, none
// under a pool pause.
// PROCESS: `LANE_HOLD_RELEASED.reminded_once`
pub(super) fn remind(
    clone: &Path,
    common: &Path,
    here: Option<&Path>,
    s: &Standing,
    stale: Option<f64>,
) -> Option<String> {
    coordinators(common, here).then_some(())?;
    let due = deliberate::due(s, deliberate::bound(&l7r_base::env::opt), stale);
    deliberate::remind_once(common, clone, s, due).map(|r| format!("pool-idle: {r}"))
}
