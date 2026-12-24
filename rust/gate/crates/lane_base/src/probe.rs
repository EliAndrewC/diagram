// The lock's probe: whether the runner's lock file is free, asked of the kernel's own `flock(2)` on an open file, and the runner's
// release of that lock. No program is started for it: `flock(1)` took milliseconds a look, and a wait on a runner looks every 20 ms.

use std::os::fd::AsRawFd as _;

extern "C" {
    fn flock(fd: i32, operation: i32) -> i32;
}

// `LOCK_EX | LOCK_NB`: the lock asked for alone and without a wait.
// PROCESS: NONE
const TRY: i32 = 2 | 4;
// `LOCK_UN`.
// PROCESS: NONE
const LET_GO: i32 = 8;

// The lock asked for at once on `f`, without waiting: true where it was got. It is then let go by name and not by the file's close:
// a close frees it only once every copy of the descriptor is closed, and a child that another thread of the caller forks holds a
// copy until its `exec`, so a lock already let go would still read as held.
//
// Any failure is read as the lock held, the reading that starts no second runner.
#[must_use]
pub fn free(f: &std::fs::File) -> bool {
    let got = asked(f, TRY);
    if got {
        asked(f, LET_GO);
    }
    got
}

// Whether the kernel did `operation` on `f`. Neither of the two used here waits, so no signal can cut one short.
fn asked(f: &std::fs::File, operation: i32) -> bool {
    // SAFETY: `f` is open for the length of the call, and flock(2) reads its two numbers alone
    unsafe { flock(f.as_raw_fd(), operation) == 0 }
}

// The runner's lock let go before the file closes, for the reason given on [`free`].
pub fn release(lock: std::fs::File) {
    asked(&lock, LET_GO);
    drop(lock);
}

#[cfg(test)]
mod tests;
