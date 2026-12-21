// A STANDING HOLD, READ (494 T35, split from the lane crate's `hold.rs`, which keeps the two writers and the rules): whether one stands
// and the lines the verbs say of it.
// PROCESS: `LANE_HOLD_RELEASED.runner_held`

use std::path::Path;
use std::time::SystemTime;

use l7r_lane::lane_hold::{self, Hold};

use crate::locks as runner;

// The hold standing under `common`, where one does.
#[must_use]
pub fn standing(common: &Path) -> Option<Hold> {
    lane_hold::read(common)
}

// Seconds since the epoch.
#[must_use]
pub fn now() -> f64 {
    SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs_f64()
}

// `make lane`'s first line of a standing hold at `now`, with the runner still finishing its batch where one lives; empty with none.
#[must_use]
pub fn status_line(common: &Path, now: f64) -> String {
    let Some(h) = standing(common) else {
        return String::new();
    };
    let runner = match (runner::held(common), lane_hold::winding(common)) {
        // 477 T751: a wind-down parks the batch rather than finishing it
        (true, Some(_)) => {
            "; the runner parks its batch in flight at its next safe point (a wind-down)"
        }
        (true, None) => "; the runner is finishing its batch in flight",
        (false, _) => "",
    };
    format!(
        "lane: HELD ({}) - no lane runner starts and make lane-start starts only the correctness tier's until make lane-release{runner}\n",
        h.said(now)
    )
}

// What a start refused under `h` says at `now`: `make lane-start`'s stderr, and the reason no runner follows a build.
#[must_use]
pub fn refusal(h: &Hold, now: f64) -> String {
    format!(
        "lane: the lane is held ({}): no runner started - make lane-release lifts the hold, and starts the runner where hand-ins wait\n",
        h.said(now)
    )
}

// What `make lane-start` under `h` says at `now` (461 T184): the lane's runner not started, the correctness tier's started alone -
// the hold does not hold that tier (`runner::check`'s doc), so a start under it is no refusal.
#[must_use]
pub fn alone(h: &Hold, now: f64) -> String {
    format!(
        "lane: the lane is held ({}): the lane's runner is not started - make lane-release lifts the hold, and starts it where hand-ins wait; the correctness tier's runner, which the hold does not hold, starts alone\n",
        h.said(now)
    )
}

// What a hand-in made under `h` is told at `now`, in one line.
#[must_use]
pub fn queued(h: &Hold, now: f64) -> String {
    format!(
        "lane: the lane is held ({}): this hand-in is committed and queued, and no runner is started - make lane-release starts it\n",
        h.said(now)
    )
}

#[cfg(test)]
mod tests;
