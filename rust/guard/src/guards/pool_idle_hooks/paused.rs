// PROCESS: `POOL_TREES_KEPT_BUSY.pause_silences`
//! THE POOL'S PAUSE AT THE COORDINATOR'S STOP (468 T140; moved out of `pool_idle_hooks.rs` by 477 T401, which grew it): the pause
//! standing under the coordinator's clone, its pass recorded (`pool-paused`) - and, first, a soft cap's pause whose cap in force has
//! passed the figure it was made at (`shared::pool_hold::soft_cap`) taken out of the file, said once: at the end of the Stop's block
//! where a rule holds the Stop, else printed, and recorded (`soft-cap-lifted`). A subagent's Stop reads no pause and lifts none.
// GUARD_EDIT_OK: feature 477 T401 - adding an operation, the soft cap's pause lifted at the coordinator's Stop once its cap passes its usage

use std::path::Path;

use crate::protocol::Event;
use crate::shared::log::fire;
use crate::shared::pool_hold::{self, soft_cap};
use crate::shared::session::Session;
use crate::shared::state::field;

use super::common_of;

/// The pool's pause standing under the coordinator's `clone` (none for a subagent), its pass recorded; with it, the line of a soft
/// cap's pause this Stop lifted (477 T401), once.
pub(super) fn read(
    event: &Event,
    session: &Session,
    clone: Option<&Path>,
) -> (Option<pool_hold::Pause>, Option<String>) {
    let coordinator = field(&event.input, "agent_id").is_empty();
    let Some(common) = clone.filter(|_| coordinator).map(common_of) else {
        return (None, None);
    };
    let caps = soft_cap::cap_dir(&crate::shared::env::opt);
    // a write that fails leaves the pause standing, lifted for every reader all the same (`pool_hold::paused`): said next Stop
    let lifted = pool_hold::lift_raised(&common, caps.as_deref())
        .ok()
        .flatten();
    if let Some(line) = &lifted {
        fire(
            "pool-idle",
            "passed",
            line,
            "soft-cap-lifted",
            &event.input,
            session,
        );
    }
    let paused = pool_hold::paused_in(&common, caps.as_deref());
    if let Some(z) = &paused {
        fire(
            "pool-idle",
            "passed",
            &z.reason,
            "pool-paused",
            &event.input,
            session,
        );
    }
    (paused, lifted)
}
