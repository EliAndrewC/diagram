// A stop's read of the runner past its first instant (464 T108).

use std::path::Path;

use crate::locks::{held_at, holder_at, within};

// How long a stop waits out a runner's first instant, its lock held but its pid not yet the holder's (s; a GUESS knob: the window is
// a pid's write or an image's exec, milliseconds unloaded).
pub(crate) const SETTLE_S: f64 = 2.0;

// [`holder_at`], waited for up to `secs` while the lock is held but names no live holder (464 T108: a stop in that window said "no
// runner" with exit 0 and left the runner running, `a_stop_that_cannot_leave_its_request_says_why` red once under load).
pub(crate) fn settled_holder_at(path: &Path, secs: f64) -> Option<u32> {
    let pid = std::cell::Cell::new(None);
    within(secs, || {
        pid.set(holder_at(path));
        pid.get().is_some() || !held_at(path)
    });
    pid.get()
}
