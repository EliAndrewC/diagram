// PROCESS: `COORDINATOR_KEPT_AWAKE.deliberate_stop`
// PROCESS: `LANE_HOLD_RELEASED`
//
// A DELIBERATE STOP AT THE COORDINATOR'S STOP (`karo_lane::deliberate`): a recorded `make lane-hold` standing under the coordinator's
// clone is a stop someone chose, and it stops every runner. While it stands the lane at rest is the hold working and no fault, so
// the lane rule's stall holds (`Lane::Stalled`, `Lane::Held`) are not asked, and a passing Stop prints the hold's one line. An owed
// dispatch, or an owed list with nothing to wake the session, still blocks the Stop, since the lane's hold stopped neither.
//
// The hold itself is named by a reminder said ONCE a hold, so that one forgotten is found without a block at every Stop: past
// `DELIBERATE_STOP_REMIND_S`, or with hand-ins waiting past `LANE_HOLD_STALE_S` (not read under a pool pause, which silences that
// bound), the Stop is held once with the hold's line and its release command, and no escape is asked. A pool pause alone silences
// nothing here (`COORDINATOR_KEPT_AWAKE.pause_holds_wake`). A subagent's Stop reads no hold.

use std::path::Path;

use serde_json::Value;

use karo_base::state::field;
use karo_lane::deliberate;
use karo_lane::lane_hold::{self, Standing};
use karo_lane::lane_wake::Reading;
use karo_text::builder_pool;

// The hold standing under the coordinator's `clone` at `now`, from the Stop's one reading `read`; none for a subagent (its `input`
// carries an `agent_id`), with no clone, or with no hold.
pub(super) fn read<'a>(
    input: &Value,
    clone: Option<&Path>,
    read: Option<&'a Reading>,
    now: f64,
) -> Option<Standing<'a>> {
    clone.filter(|_| field(input, "agent_id").is_empty())?;
    lane_hold::standing_in(read?, now)
}

// Whether the session standing in the tree `here` is the coordinator's under the git common directory `common`: where the pool
// names the coordinator's tree, `here` is that tree; where it names none, every session counts as the coordinator's. The session's
// clone cannot tell it: in the develop branch layout it answers the coordinator's tree from every tree.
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
    let due = || deliberate::due(s, deliberate::bound(&karo_text::env::opt), stale);
    deliberate::remind_once(common, clone, s, due).map(|r| format!("pool-idle: {r}"))
}

// The hold's line at a passing Stop of the session standing in `here`: at each, but a hold of the GM's own once a day
// (`karo_lane::deliberate::line_due`) and to the coordinator alone, so that no other session uses it up; with it, that saying's record.
// PROCESS: `COORDINATOR_KEPT_AWAKE.deliberate_stop`
pub(super) fn passing(
    clone: &Path,
    common: &Path,
    here: Option<&Path>,
    s: &Standing,
) -> Option<(String, Option<Value>)> {
    if deliberate::gms(common, s) && !coordinators(common, here) {
        return None;
    }
    deliberate::line_due(common, clone, s, karo_os::iso::now())
}
