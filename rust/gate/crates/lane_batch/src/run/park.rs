// Parks the batch in flight when a hold winds the lane down: `make lane-hold WIND_DOWN=1`, or any hold that stands while the pool
// is paused (`karo_lane::lane_hold::winding`). A runner that ended only between batches would go on starting gates and builders
// long after the hold, and the machine would not be quiet. A plain hold, such as one for a landing by hand, still lets the batch
// finish: it waits for the tree and not for quiet.
//
// The batch is parked at its next safe point. One is before each gate the runner starts, since every gate names its attempt file
// first (`attempt_named` in `attempt.rs`): a `park` line in the lane's log names the batch and what it parked before, and the step
// ends with [`PARKED`]'s error, which the runner's loop reads as the hold itself, so that its supervisor restarts nothing. The
// other is a builder's launch: the batch's fix-up (`dispatch::builder::owe_with`) and the run list's next task
// (`dispatch::run::sweep`) start none under a wind-down.
//
// The batch stays open with every line it had. `make lane-release` starts the runner, whose resume runs it on as after any stop.
// PROCESS: `LANE_HOLD_RELEASED.wind_down_parks`

use serde_json::json;

use super::Lane;
use crate::log::{self, Batch};

// How the step's error opens where it parked. The runner's loop reads it as the hold's end, not as a failure.
pub const PARKED: &str = "lane: parked for the wind-down";

// Whether the step's error `e` is a park.
#[must_use]
pub fn parked(e: &str) -> bool {
    e.starts_with(PARKED)
}

// The safe point before `what`, a gate attempt. Where the lane winds down, the open batch's `park` line is written and the step
// ended with [`PARKED`]'s error; otherwise nothing is done.
//
// # Errors
//
// The park, or a line that could not be written.
pub fn before(l: &Lane, what: &str) -> Result<(), String> {
    let Some(why) = karo_lane::lane_hold::winding(l.common) else {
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
