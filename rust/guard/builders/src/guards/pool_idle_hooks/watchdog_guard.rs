// PROCESS: `COORDINATOR_KEPT_AWAKE.watchdog_guarded`
// PROCESS: `COORDINATOR_KEPT_AWAKE.coordinator_alone`
//
// THE WATCHDOG'S GUARD, RUN BY THE SESSION'S HOOKS: `karo-guard --watchdog-guard`, an `asyncRewake` entry of `.claude/settings.json` at
// `SessionStart` and at each `Stop` (`karo-hook WatchdogGuard`), beside the watchdog's own (`autostart.rs`) and for the same session
// alone. It waits (`karo_lane::lane_wake::watchdog::guard`) until no watchdog has run for its bound, and its exit 2 wakes the session
// with the line. One runs for a clone, by its lock: each later Stop's finds it held and ends at once, or takes it over from one that has
// run for hours (`guard::take`), since the entry's `timeout` would end that one unseen.

use std::path::Path;
use std::time::Duration;

use serde_json::Value;

use super::autostart::{answer, coordinator_tree};
use super::common_of;
use karo_base::state::field;
use karo_hooks::protocol::Reply;
use karo_lane::lane_wake::watchdog::guard;
use karo_lane_facts::agent;
use karo_lane_facts::session_proc;

// The last write of the file at `path`, epoch seconds.
fn written(path: &str) -> Option<f64> {
    let at = std::fs::metadata(path).ok()?.modified().ok()?;
    let at = at.duration_since(std::time::UNIX_EPOCH).ok()?;
    Some(at.as_secs_f64())
}

// `karo-guard --watchdog-guard`: the input `stdin` of a `SessionStart` or a `Stop` read; the guard run for the coordinator's own
// session where none runs, its line on stderr with exit 2; exit 0 and nothing said otherwise.
#[must_use]
pub fn cli(stdin: &str) -> Reply {
    let input: Value = serde_json::from_str(stdin).unwrap_or_default();
    let Some(tree) = coordinator_tree(&input, agent::headless_here()) else {
        return answer(None, "");
    };
    let common = common_of(&tree);
    let bounds = guard::Bounds::of(&karo_text::env::opt);
    let start = field(&input, "hook_event_name") == "SessionStart";
    let Some(_held) = guard::take(&common, &bounds, start, karo_os::iso::now()) else {
        return answer(None, "");
    };
    let proc =
        karo_text::env::opt(karo_os::session::PROC_ENV).unwrap_or_else(|| "/proc".to_owned());
    let session = session_proc::session(Path::new(&proc), std::process::id());
    let said = guard::watch(&guard::Guard {
        common: &common,
        bounds,
        now: &karo_os::iso::now,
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
