// PROCESS: `COORDINATOR_KEPT_AWAKE.watchdog_guarded`
// PROCESS: `COORDINATOR_KEPT_AWAKE.coordinator_alone`
//
// THE WATCHDOG'S GUARD, RUN BY THE SESSION'S HOOKS: `l7r-guard --watchdog-guard`, an `asyncRewake` entry of `.claude/settings.json` at
// `SessionStart` and at each `Stop` (`l7r-hook WatchdogGuard`), beside the watchdog's own (`autostart.rs`) and for the same session
// alone. It waits (`l7r_lane::lane_wake::watchdog::guard`) until no watchdog has run for its bound, and its exit 2 wakes the session
// with the line. One runs for a clone, by its lock: each later Stop's finds it held and ends at once.
//
// A session's start waits for the lock past one look of a guard whose session has just ended, which holds it until that look.

use std::path::Path;
use std::time::Duration;

use serde_json::Value;

use super::autostart::{answer, coordinator_tree};
use super::common_of;
use l7r_base::state::field;
use l7r_hooks::protocol::Reply;
use l7r_lane::lane_wake::watchdog::guard;
use l7r_lane_facts::agent;
use l7r_lane_facts::session_proc;

// PROCESS: NONE - What a session's start waits past the running guard's own look, in seconds: its waking and ending.
const HANDOVER_S: f64 = 5.0;

// The last write of the file at `path`, epoch seconds.
fn written(path: &str) -> Option<f64> {
    let at = std::fs::metadata(path).ok()?.modified().ok()?;
    let at = at.duration_since(std::time::UNIX_EPOCH).ok()?;
    Some(at.as_secs_f64())
}

// `l7r-guard --watchdog-guard`: the input `stdin` of a `SessionStart` or a `Stop` read; the guard run for the coordinator's own
// session where none runs, its line on stderr with exit 2; exit 0 and nothing said otherwise.
#[must_use]
pub fn cli(stdin: &str) -> Reply {
    let input: Value = serde_json::from_str(stdin).unwrap_or_default();
    let Some(tree) = coordinator_tree(&input, agent::headless_here()) else {
        return answer(None, "");
    };
    let common = common_of(&tree);
    let bounds = guard::Bounds::of(&l7r_text::env::opt);
    let wait = if field(&input, "hook_event_name") == "SessionStart" {
        bounds.poll_s + HANDOVER_S
    } else {
        0.0
    };
    let lock = l7r_text::names::lane_dir(&common).join(guard::LOCK);
    let Ok(Some(_held)) = l7r_os::tool::flock_within(&lock, wait) else {
        return answer(None, "");
    };
    let proc = l7r_text::env::opt(l7r_os::session::PROC_ENV).unwrap_or_else(|| "/proc".to_owned());
    let session = session_proc::session(Path::new(&proc), std::process::id());
    let said = guard::watch(&guard::Guard {
        common: &common,
        bounds,
        now: &l7r_os::iso::now,
        sleep: &|s| std::thread::sleep(Duration::from_secs_f64(s.max(0.0))),
        active: &|| written(field(&input, "transcript_path")),
        live: &|| session.is_none_or(|pid| Path::new(&proc).join(pid.to_string()).is_dir()),
    });
    said.map_or_else(
        || answer(None, ""),
        |line| answer(Some(0), &format!("{line}\n")),
    )
}

#[cfg(test)]
mod tests;
