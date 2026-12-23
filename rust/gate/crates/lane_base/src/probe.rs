// The lock's probe: whether the runner's `flock` on its lock file is free, asked of `flock(1)` on an open file handed over as its
// stdin, and the runner's own release of it. A `flock` that gave no answer is asked again and never read as an answer.

use std::time::Duration;

use l7r_gate_core::spawn::{SPAWN_PAUSE_MS, SPAWN_TRIES};

// The lock asked for at once on `f`, without waiting: true where it was got. It is then let go by `flock -u` and not by the
// file's close: a close frees it only once every copy of the descriptor is closed, and a child that another thread of the caller
// forks holds a copy until its `exec`, so a lock already let go would still read as held.
//
// Under load a `flock` can fail to answer, and it is then asked again ([`answered`]). Only where no answer came at all is the
// lock read as held, the reading that starts no second runner. A `-u` follows every try but a refused one, since a `flock -n`
// that took the lock and lost its answer leaves it on `f`.
#[must_use]
pub fn free(f: &std::fs::File) -> bool {
    let got = answered("flock", f, "-n");
    if got != Some(false) {
        let _ = answered("flock", f, "-u");
    }
    got == Some(true)
}

// `program <mode> 0` on `f`, asked up to [`SPAWN_TRIES`] times while it gives no answer, [`SPAWN_PAUSE_MS`] apart: whether the
// lock was taken (`flock(1)` exits 0) or is held by another (exits 1). None where no try answered: it did not start, or it ended
// by a signal or another code. `program` is a parameter so that a test can name one that never answers.
fn answered(program: &str, f: &std::fs::File, mode: &str) -> Option<bool> {
    (0..SPAWN_TRIES).find_map(|n| {
        if n > 0 {
            std::thread::sleep(Duration::from_millis(SPAWN_PAUSE_MS));
        }
        asked(program, f, mode).ok().flatten()
    })
}

// One try of [`answered`]: its answer, `None` where the child ended otherwise, the error where it could not be started.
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

// The runner's lock let go by `flock -u` before the file closes, for the reason given on [`free`].
pub fn release(lock: std::fs::File) {
    let _ = answered("flock", &lock, "-u");
    drop(lock);
}

#[cfg(test)]
mod tests;
