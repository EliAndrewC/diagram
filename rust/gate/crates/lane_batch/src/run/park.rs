// THE WIND-DOWN'S PARK (feature 477 T751): a hold that winds the lane down - `make lane-hold WIND_DOWN=1`, or any hold standing under
// the pool's pause (`l7r_lane::lane_hold::winding`) - parks the batch in flight at its next SAFE POINT rather than finishing it:
// before each gate the runner starts (every gate names its attempt file first, `attempt.rs`'s `attempt_named`: the landing, a
// bisection's prefix or base, the gate alone, a reviewed batch's attempt and the gate beside a review) one `park` line of the lane's
// log names the batch and what it parked before, and the step ends with [`PARKED`]'s error, which the runner's loop
// (`runner::work`) ends on as on the hold itself - its `stop` line `why` `make lane-hold`, so the supervisor restarts nothing. The
// batch stays open with every line it had (its carries, its runs, its fix-up's owed line): `make lane-release` starts the runner,
// whose resume runs it on as after any stop with the batch open. A builder's launch is the other safe point: the batch's fix-up
// (`dispatch::builder::owe_with`) and the run list's next task (`dispatch::run::sweep`) start none under a wind-down.
//
// WHY: on 2026-12-17 the GM's filesystem cutover held the lane (`make lane-hold`), and the runner, ending only between batches,
// went on finishing its batch in flight - its fix-up builder r605 dispatched at 16:24Z, about 10 minutes after the hold, and further
// gate attempts compiling the workspace - so the hold was not quiet. A plain hold (a landing by hand) still lets the batch finish:
// that hold waits for the tree, not for quiet.
// PROCESS: `LANE_HOLD_RELEASED.wind_down_parks`

use serde_json::json;

use super::Lane;
use crate::log::{self, Batch};

// How the step's error opens where it parked: the runner's loop reads it as the hold's end, not a failure.
pub const PARKED: &str = "lane: parked for the wind-down";

// Whether the step's error `e` is a park.
#[must_use]
pub fn parked(e: &str) -> bool {
    e.starts_with(PARKED)
}

// THE SAFE POINT before `what` (a gate attempt): where the lane winds down, the open batch's `park` line written and the step ended
// with [`PARKED`]'s error naming it; else nothing.
//
// # Errors
//
// The park, or a line that could not be written.
pub(super) fn before(l: &Lane, what: &str) -> Result<(), String> {
    let Some(why) = l7r_lane::lane_hold::winding(l.common) else {
        return Ok(());
    };
    let open = log::batches(&log::read(l.common)).pop().filter(Batch::open);
    let mut line = json!({"before": what, "why": why});
    let batch = open.map_or_else(
        || "no batch".to_owned(),
        |b| {
            line["batch"] = json!(b.id);
            format!("batch {}", b.id)
        },
    );
    l.append("park", &line)?;
    Err(format!(
        "{PARKED}: {batch} parked before {what} ({why}) - make lane-release starts the runner on it again"
    ))
}
