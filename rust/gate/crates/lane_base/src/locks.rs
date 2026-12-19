// THE RUNNERS' LOCKS AND KNOBS (494 T35, moved down from `runner.rs`): who holds the lane's runner's lock, the waits and the seconds a
// knob names - read by the dispatch, the wake, the tier and the runner alike, so they sit under all of them.

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use crate::log;
use crate::probe::free;

// The runner's lock, in the lane's directory.
pub const LOCK: &str = "lane.lock";

// The stop request `make lane-stop` leaves for the runner, in the lane's directory.
pub const STOP: &str = "stop-request";

// The `why` of the `stop` line of a runner a hold ended (461 T152), and of one that left at its start under a hold.
pub const HELD: &str = "make lane-hold";

// The launcher's file name (`scripts/gates/l7r-gate.sh`): a runner program so named is built before the spawn ([`prebuild`]).
pub const LAUNCHER: &str = "l7r-gate.sh";

// GUESS knob (`LANE_IDLE_S`, plan D2; `docs/process/audits/lane-runner.md`): the seconds with no hand-in after which the runner ends. A stopped
// runner costs one restart at the next hand-in (which starts it again), a running idle one a sleeping process; an hour keeps it up
// across a builder's usual stretch between hand-ins without leaving it overnight.
pub const LANE_IDLE_S: f64 = 3600.0;

// GUESS knob (`LANE_POLL_S`): the loop's period. A hand-in waits at most this long to be seen, against a gate of minutes; each tick
// reads the pool's log, the done refs and the lane's log.
pub const POLL_S: f64 = 5.0;

// GUESS: how long a start waits for the runner it spawned to hold the lock before it says it failed - from the spawn to the lock
// only: the launcher's rebuild of a stale `l7r-gate` runs before the spawn and is waited for whole ([`prebuild`], 461 T51).
pub const START_WAIT_S: f64 = 5.0;

// GUESS knob (`LANE_DEAD_GRACE_S`): how long no runner must hold the lock over an open batch before the wait calls it dead - past a
// start's `START_WAIT_S` (5 s) and a short rebuild of the lane tree's `l7r-gate` (461 T51), short against a gate's minutes.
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

// Whether a runner holds the lock file `lock` (the lane's, or the correctness tier's: `check::LOCK`, 461 T135).
#[must_use]
pub fn held_at(lock: &Path) -> bool {
    std::fs::File::open(lock).is_ok_and(|f| !free(&f))
}

// The live runner's pid: the lock held, and the pid written there only where that process holds the lock itself ([`holds`]).
// Why the second test (461 T62): a runner takes the lock BEFORE it writes its pid - it cannot write first without overwriting a live
// runner's pid on losing the race - so for that instant the file still names the last runner, killed; read alone, a stop then
// signalled that dead, possibly reused, pid's group (red 1 of 60 at load 31-86, 2026-11-27). In the window this is `None`.
#[must_use]
pub fn holder(common: &Path) -> Option<u32> {
    holder_at(&lock_path(common))
}

// [`holder`] of the lock file `path` (the lane's, or the correctness tier's, 461 T135).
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

// The runner's command line, which the stall watchdog matches exactly (`stall_watchdog_hooks/pass.rs`, `runs_lane`).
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

// The variable a runner replacing itself hands its lock's descriptor down in ([`work_cli`], [`adopt`]; 461 T153). Among
// [`run::STRIPPED`]: no start's spawn and no `make` of a batch inherits it.
pub const LOCK_FD: &str = "L7R_LANE_LOCK_FD";

#[cfg(test)]
pub(crate) mod tests;
