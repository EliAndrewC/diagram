// The runners' locks and knobs: who holds a runner's lock, the waits, and the seconds a knob names. The dispatch, the wake, the
// tier and the runner all read them, so they sit under all of those.

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use crate::log;
use crate::probe::free;

// The runner's lock, in the lane's directory.
pub const LOCK: &str = "lane.lock";

// The stop request `make lane-stop` leaves for the runner, in the lane's directory.
pub const STOP: &str = "stop-request";

// The `why` of the `stop` line of a runner that a hold ended, and of one that left at its start under a hold.
pub const HELD: &str = "make lane-hold";

// The launcher's file name (`scripts/gates/l7r-gate.sh`): a runner program of this name is built before the spawn.
pub const LAUNCHER: &str = "l7r-gate.sh";

// GUESS knob (`LANE_IDLE_S`; `docs/process/audits/lane-runner.md`): the seconds with no hand-in after which the runner ends. A
// stopped runner costs one restart at the next hand-in, a running idle one a sleeping process. An hour keeps it up across a
// builder's usual stretch between hand-ins without leaving it on overnight.
pub const LANE_IDLE_S: f64 = 3600.0;

// GUESS knob (`LANE_POLL_S`): the loop's period. A hand-in waits at most this long to be seen, against a gate of minutes; each tick
// reads the pool's log, the done refs and the lane's log.
pub const POLL_S: f64 = 5.0;

// GUESS: how long a start waits for the runner it spawned to hold the lock before it says it failed. It covers the spawn alone: a
// stale `l7r-gate` is rebuilt before the spawn, and that build is waited for whole.
pub const START_WAIT_S: f64 = 5.0;

// GUESS knob (`LANE_DEAD_GRACE_S`): how long no runner must hold the lock over an open batch before the runner is called dead. It
// is longer than a start's [`START_WAIT_S`] and a short rebuild of the lane tree's `l7r-gate`, and short against a gate's
// minutes.
pub const DEAD_GRACE_S: f64 = 30.0;

// GUESS: how long a stop waits for the runner to end - after the batch in flight, or after TERM before KILL with `NOW=1`.
pub const STOP_WAIT_S: f64 = 10.0;

// The lock's path under the git common directory `common`.
#[must_use]
pub fn lock_path(common: &Path) -> PathBuf {
    common.join(log::DIR).join(LOCK)
}

// The stop request's path under `common`.
#[must_use]
pub fn stop_path(common: &Path) -> PathBuf {
    common.join(log::DIR).join(STOP)
}

// Whether a runner holds the lock: the file opened (never made) and [`free`] asked of it.
#[must_use]
pub fn held(common: &Path) -> bool {
    held_at(&lock_path(common))
}

// Whether a runner holds the lock file `lock` (the lane's, or the correctness tier's: `check_lock::LOCK`).
#[must_use]
pub fn held_at(lock: &Path) -> bool {
    std::fs::File::open(lock).is_ok_and(|f| !free(&f))
}

// The live runner's pid: the lock held, and the pid written there only where that process holds the lock itself ([`holds`]). The
// second test is needed because a runner takes the lock before it writes its pid (writing first could overwrite a live runner's),
// so for an instant the file still names the last runner. Read alone, it would have a stop signal that dead pid's group, which
// another process may have by now. In that instant this is `None`.
#[must_use]
pub fn holder(common: &Path) -> Option<u32> {
    holder_at(&lock_path(common))
}

// [`holder`] of the lock file `path` (the lane's, or the correctness tier's).
#[must_use]
pub fn holder_at(path: &Path) -> Option<u32> {
    if !held_at(path) {
        return None;
    }
    std::fs::read_to_string(path)
        .ok()?
        .trim()
        .parse()
        .ok()
        .filter(|pid| holds(*pid, path))
}

// Whether process `pid` holds the `flock` on `lock`: one of its descriptors is that file (by device and inode) and the kernel's
// `/proc/<pid>/fdinfo/<fd>` lists a `FLOCK` lock on it - which the kernel shows only on the open file holding the lock, never on
// another open of the same file. A dead pid, a zombie (its descriptors closed) or a pid reused by another process holds none.
#[must_use]
pub fn holds(pid: u32, lock: &Path) -> bool {
    use std::os::unix::fs::MetadataExt as _;
    let proc = PathBuf::from(format!("/proc/{pid}"));
    std::fs::metadata(lock).is_ok_and(|want| {
        std::fs::read_dir(proc.join("fd"))
            .into_iter()
            .flatten()
            .flatten()
            .filter(|fd| {
                std::fs::metadata(fd.path())
                    .is_ok_and(|m| (m.dev(), m.ino()) == (want.dev(), want.ino()))
            })
            .any(|fd| {
                std::fs::read_to_string(proc.join("fdinfo").join(fd.file_name()))
                    .is_ok_and(|info| flocked(&info))
            })
    })
}

// A descriptor's `fdinfo` lists a `FLOCK` lock held on its open file.
fn flocked(info: &str) -> bool {
    info.lines()
        .any(|l| l.starts_with("lock:") && l.contains("FLOCK"))
}

// The runner's command line. The stall watchdog matches it exactly
// (`rust/guard/run_state/src/guards/stall_watchdog_hooks/pass.rs`, `runs_lane`), so a change here is a change there.
#[must_use]
pub fn argv(exe: &Path, common: &Path) -> Vec<String> {
    vec![
        exe.to_string_lossy().into_owned(),
        "lane".to_owned(),
        "--work".to_owned(),
        common.to_string_lossy().into_owned(),
    ]
}

// Wait up to `secs` for `done`, asking it every 20 ms and at least once.
pub fn within(secs: f64, done: impl Fn() -> bool) -> bool {
    let end = Instant::now() + Duration::from_secs_f64(secs.max(0.0));
    loop {
        if done() {
            return true;
        }
        if Instant::now() >= end {
            return false;
        }
        std::thread::sleep(Duration::from_millis(20));
    }
}

// A knob's seconds from `env`, else its default; a value that is no number is refused naming it.
pub fn knob(env: &dyn Fn(&str) -> Option<String>, name: &str, default: f64) -> Result<f64, String> {
    env(name).map_or(Ok(default), |v| {
        v.trim()
            .parse()
            .map_err(|_| format!("lane: {name}={v} is no number of seconds\n"))
    })
}

// The variable in which a runner that replaces itself hands down its lock's descriptor, so that the lock is never free in
// between. It is among [`crate::ask::STRIPPED`]: no start's spawn and no `make` of a batch inherits it.
pub const LOCK_FD: &str = "L7R_LANE_LOCK_FD";

#[cfg(test)]
pub(crate) mod tests;
