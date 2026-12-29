// PROCESS: DISK_SWEPT_BY_AGE.swept_hourly
// The hourly disk sweep's start. A runner looks beside its step (`super::run::with_beside`), so the sweep needs no session, no prompt and
// no quiet machine. The sweep itself is the guard's (`rust/guard/upkeep/src/guards/scratch_sweep_hooks/sweep/hourly.rs`), a process of its
// own at idle priority that outlives the runner that started it.
//
// It is due an hour after the last start, or at once where the disk that holds the repository and the build output has less than
// [`LOW_GB`] free, though never within [`AGAIN_S`] of the last start: a disk that a sweep could not relieve is not walked without end. The
// start is stamped before it is made, for both runners to read. Two that start one in the same instant do no harm, since a sweep that
// finds another's lock held ends.

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use karo_text::names::lane_dir;

use crate::locks::knob;

// The seconds between two looks, each a stamp's time and one `df`.
// PROCESS: GUESS
pub const CHECK_S: f64 = 60.0;
// GUESS knob: the seconds between two sweeps; 0 starts none.
// PROCESS: DISK_SWEPT_BY_AGE.swept_hourly
pub const EVERY_S: f64 = 3600.0;
pub const EVERY_KNOB: &str = "KARO_SWEEP_EVERY_S";
// GUESS knob: below this many gigabytes free a sweep is started at once. The disk fell by 14 GB in 40 minutes on 2026-12-24, so this
// leaves over an hour before the floor at which a gate refuses to start (15 GB).
// PROCESS: DISK_SWEPT_BY_AGE.swept_hourly
pub const LOW_GB: f64 = 40.0;
pub const LOW_KNOB: &str = "KARO_SWEEP_LOW_GB";
// GUESS: the least seconds between two starts, however short the disk.
// PROCESS: DISK_SWEPT_BY_AGE.swept_hourly
pub const AGAIN_S: f64 = 600.0;

// The stamp in the lane's directory: its time is the last start's.
pub const STARTED: &str = "disk-sweep.started";

// Whether a sweep is due, the last started `since` seconds ago (None: never) and `free` bytes left, by the knobs `every` and `low`.
#[must_use]
pub fn due(since: Option<f64>, free: Option<f64>, every: f64, low: f64) -> bool {
    let short = free.is_some_and(|f| f < low * 1e9);
    every > 0.0 && since.is_none_or(|s| s >= every || (short && s >= AGAIN_S))
}

// The free bytes of the disk holding `dir`; None where `df` cannot say.
fn free(dir: &Path) -> Option<f64> {
    let out = Command::new("df")
        .args(["-B1", "--output=avail"])
        .arg(dir)
        .output()
        .ok()?;
    let text = String::from_utf8_lossy(&out.stdout);
    text.lines().last()?.trim().parse().ok()
}

// The guard that sweeps: the shared tools' running build (`karo_os::kept_build`), else the one beside the runner's own `exe`.
fn guard(exe: &Path, env: &dyn Fn(&str) -> Option<String>) -> Option<PathBuf> {
    let set = |k: &str| env(k).filter(|v| !v.is_empty()).map(PathBuf::from);
    let tools = set("KARO_TOOLS_DIR").or_else(|| Some(set("HOME")?.join(".cache/l7r-tools")));
    tools
        .map(|t| karo_os::kept_build::link(&t).join("karo-guard"))
        .into_iter()
        .chain([exe.with_file_name("karo-guard")])
        .find(|p| p.is_file())
}

// A look on the runner's own environment `env`: whether a sweep was started. None is in a test harness, which is no runner.
pub fn sweep(common: &Path, env: &dyn Fn(&str) -> Option<String>) -> bool {
    look(common, crate::gate::exe().as_deref(), env)
}

// [`sweep`] by the runner whose program is `exe`; with none, nothing is started.
fn look(common: &Path, exe: Option<&Path>, env: &dyn Fn(&str) -> Option<String>) -> bool {
    // a knob that is no number is the default
    let every = knob(env, EVERY_KNOB, EVERY_S).unwrap_or(EVERY_S);
    let low = knob(env, LOW_KNOB, LOW_GB).unwrap_or(LOW_GB);
    let stamp = lane_dir(common).join(STARTED);
    let since = std::fs::metadata(&stamp)
        .and_then(|m| m.modified())
        .ok()
        .map(|t| t.elapsed().unwrap_or_default().as_secs_f64());
    if !due(since, free(common), every, low) {
        return false;
    }
    let Some(guard) = exe.and_then(|e| guard(e, env)) else {
        return false;
    };
    // an unstamped start would be made again at each look
    std::fs::write(&stamp, "").is_ok()
        && Command::new("setsid")
            .args(["-f", "nice", "-n", "19", "ionice", "-c", "3"])
            .arg(guard)
            .args(["--scratch-sweep", "hourly", "act"])
            .current_dir("/")
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .is_ok_and(|s| s.success())
}

#[cfg(test)]
mod tests;
