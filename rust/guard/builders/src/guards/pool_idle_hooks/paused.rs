// PROCESS: `POOL_TREES_KEPT_BUSY.pause_silences`
// THE POOL'S PAUSE AT THE COORDINATOR'S STOP. The pause that stands under the coordinator's clone is read and its pass recorded
// (`pool-paused`). Before that, a soft cap's pause is lifted once the cap in force has passed the usage it was made at
// or the account's week has reset (`karo_base::soft_cap`): it is taken out of the file, recorded (`soft-cap-lifted`) and said once, at the end of the Stop's block
// where a rule holds the Stop, else printed. A subagent's Stop reads no pause and lifts none.

use std::path::Path;

use karo_base::state::field;
use karo_hooks::protocol::Event;
use karo_lane::pool_hold;
use karo_os::log::fire;
use karo_os::session::Session;

use super::common_of;

// The pool's pause that stands under the coordinator's `clone` (none for a subagent), its pass recorded, and the line of a soft
// cap's pause that this Stop lifted.
pub(super) fn read(
    event: &Event,
    session: &Session,
    clone: Option<&Path>,
) -> (Option<pool_hold::Pause>, Option<String>) {
    let coordinator = field(&event.input, "agent_id").is_empty();
    let Some(common) = clone.filter(|_| coordinator).map(common_of) else {
        return (None, None);
    };
    let caps = karo_base::soft_cap::cap_dir(&karo_text::env::opt);
    // A write that fails is ignored: the pause then stays in the file, but every reader takes it as lifted (`pool_hold::paused`),
    // and the next Stop tries again and says it.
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
