// The `owed` line of an agent the lane's runner started ([`karo_lane_facts::agent`] tells such a session), and the lines whose agent
// ended with no reply recorded.
//
// Its `owed` line is moved ([`MOVED`] true, its [`PID`] and [`LOG`] beside it): [`super::take_unread`] passes it over, so neither
// the prompt nor `make lane-wait` wakes the coordinator, and [`super::owed::dispatch_owed`] reads it dispatched, so the Stop is not
// held for it. The coordinator is woken only where the agent ends without its reply recorded: the runner's sweep (the
// `lane_dispatch` crate's `dispatch.rs`) finds such a line by [`stranded`] and writes the same line again unmoved, which wakes as
// every `owed` line does.

use std::path::Path;

use serde_json::Value;

use super::owed;
use crate::lane_log::{batches, tail::rows, BatchState, REVIEW_FIELD};
use karo_lane_facts::agent::lives;
use karo_text::names::lane_dir;
use karo_text::names::LANE_LOG;

// The `owed` line's field, true where the runner dispatched the agent itself.
pub const MOVED: &str = "moved";
// The `owed` line's field naming the process the runner started.
pub const PID: &str = "pid";
// The `owed` line's field naming the file the agent's output goes to.
pub const LOG: &str = "agent_log";

// The `owed` line of each open batch of the lane under `common` whose review or fix-up check the runner dispatched (its last
// `owed` line carrying the bundle is [`MOVED`]), whose agent no longer lives ([`lives`], `proc`) and whose reply is not recorded:
// the lines the runner writes again unmoved, so the coordinator is woken for them.
#[must_use]
pub fn stranded(common: &Path, proc: &Path) -> Vec<Value> {
    let lane = rows(&lane_dir(common).join(LANE_LOG));
    batches(&lane)
        .into_iter()
        .filter(|b| b.open() && b.state == BatchState::Reviewing)
        .filter_map(|b| {
            b.lines
                .iter()
                .rev()
                .find(|x| x["event"] == "owed" && x[REVIEW_FIELD].is_string())
                .filter(|x| x[MOVED] == true)
                .filter(|x| !lives(proc, x[PID].as_u64().unwrap_or(0), &b.id))
                .filter(|x| !owed::replied(common, &b.id, x["fixup"].as_str()))
                .cloned()
        })
        .collect()
}

#[cfg(test)]
mod tests;
