// The runner's pid as a stop reads it, past the first instant of a runner's life.

use std::path::Path;

use l7r_lane_facts::runner::holder_at;

use crate::locks::{held_at, within};

// GUESS: how many seconds a stop waits for a runner whose lock is held but whose pid is not yet in the file. The gap is the writing
// of a pid or an `exec`, milliseconds on an unloaded machine.
pub(crate) const SETTLE_S: f64 = 2.0;

// [`holder_at`], waited for up to `secs` while the lock is held but the file names no live holder. A stop that did not wait would
// exit 0 and leave the runner running, and the correctness tier's would even say that there is none.
pub(crate) fn settled_holder_at(path: &Path, secs: f64) -> Option<u32> {
    let pid = std::cell::Cell::new(None);
    within(secs, || {
        pid.set(holder_at(path));
        pid.get().is_some() || !held_at(path)
    });
    pid.get()
}
