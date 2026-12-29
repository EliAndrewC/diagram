// The runner's pid as a stop reads it, past the first instant of a runner's life.

use std::path::Path;

use karo_gate_core::Reply;
use karo_lane_facts::runner::holder_at;

use crate::locks::{held_at, within};

// GUESS: how many seconds a stop waits for a runner whose lock is held but whose pid is not yet in the file. The gap is the writing
// of a pid or an `exec`, milliseconds on an unloaded machine.
pub(crate) const SETTLE_S: f64 = 2.0;

// [`holder_at`], waited for up to `secs` while the lock is held but the file names no live holder. A stop that did not wait would
// exit 0 and leave the runner running.
pub(crate) fn settled_holder_at(path: &Path, secs: f64) -> Option<u32> {
    let pid = std::cell::Cell::new(None);
    within(secs, || {
        pid.set(holder_at(path));
        pid.get().is_some() || !held_at(path)
    });
    pid.get()
}

// PROCESS: LANE_STOPPED_BY_COMMAND.outcome_said_last
// What either runner's stop says where [`settled_holder_at`] found no holder of `path`: a lock still held is a runner left alive, and
// is called held; only a free one means `none`, that there is no runner. `lock` is what the runner's lock is called.
pub(crate) fn no_holder(path: &Path, lock: &str, none: &str) -> Reply {
    let said = if held_at(path) {
        format!("lane: {lock} is held, but the lock file names no live holder of it (a runner taking it, not yet written) - nothing signaled; run make lane-stop again\n")
    } else {
        format!("lane: {none}\n")
    };
    super::reply(said, String::new(), 0)
}
