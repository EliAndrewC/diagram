//! THE LOCK'S PROBE (462 T639): whether the runner's `flock` on its lock file is free, asked of `flock(1)` on an open file handed over
//! as its stdin, and the runner's own release of it - each `flock` that gave no answer asked again, never read as an answer.

use std::time::Duration;

use l7r_gate_core::spawn::{SPAWN_PAUSE_MS, SPAWN_TRIES};

/// The probe: the lock asked for at once on `f`; true where it was got, and then let go at once by `flock -u` rather than by the
/// file's close, which frees it only once every copy of the descriptor is closed - and a child another thread of the caller forks
/// holds one until its `exec` (461 T14: the runner's tests read a runner that had ended, 2 runs in 10 under load).
///
/// A `flock` that gave no answer is asked again ([`answered`]), never read as the lock held (462 T639: the runner's test read a
/// killed runner's lock as still held, 1 of 16 whole-crate runs at load 160-196; a probe that failed one time in four went red 4 runs
/// in 20). Only where no answer came at all is it read as held, the reading that starts no second runner; and a `-u` follows
/// every try but a refused one, since a `flock -n` that took the lock and lost its answer leaves it on `f`.
pub(super) fn free(f: &std::fs::File) -> bool {
    let got = answered("flock", f, "-n");
    if got != Some(false) {
        let _ = answered("flock", f, "-u");
    }
    got == Some(true)
}

/// `program <mode> 0` on `f`, asked up to [`SPAWN_TRIES`] times while it gives no answer, [`SPAWN_PAUSE_MS`] between: whether the
/// lock was taken (`flock(1)` exits 0) or held by another (exits 1); none where no try answered - not started, or ended by a signal
/// or another code (`program` named so a test can name one that never answers).
fn answered(program: &str, f: &std::fs::File, mode: &str) -> Option<bool> {
    (0..SPAWN_TRIES).find_map(|n| {
        if n > 0 {
            std::thread::sleep(Duration::from_millis(SPAWN_PAUSE_MS));
        }
        asked(program, f, mode).ok().flatten()
    })
}

/// One try of [`answered`]: its answer, `None` where the child ended otherwise, the error where it could not be started.
fn asked(program: &str, f: &std::fs::File, mode: &str) -> std::io::Result<Option<bool>> {
    let status = l7r_gate_core::spawn::spawn(
        std::process::Command::new(program)
            .args([mode, "0"])
            .stdin(f.try_clone()?)
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null()),
    )?
    .wait()?;
    Ok(match status.code() {
        Some(0) => Some(true),
        Some(1) => Some(false),
        _ => None,
    })
}

/// The runner's lock let go by `flock -u` before the file closes, for [`free`]'s reason: a copy of the descriptor in a child forked
/// meanwhile would otherwise hold it past the runner's end.
pub(super) fn release(lock: std::fs::File) {
    let _ = answered("flock", &lock, "-u");
    drop(lock);
}

#[cfg(test)]
mod tests;
