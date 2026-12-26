// The coordinator's watchdog as its log and lock show it: whether it runs, whether the one that runs is a session's own or the
// stand-in the stall watchdog started, whether a recorded stop stands, and since when it has been down while the lane runs. Read by
// its start at a session's Stop (`pool_idle_hooks::autostart`), the stall watchdog's pass, the status line and the watch itself.
// Its being down must be said, since nothing else reports that the one process watching for a stall is itself gone.
//
// The stand-in ([`UNATTENDED_VAR`]): a watchdog wakes its session by ending, its hook's exit read by the harness (`asyncRewake`).
// One the stall watchdog starts has no session to wake, so it watches on instead: it takes none of the lane's `owed` lines, writes
// what it finds as such a line, which the coordinator's next prompt shows, and gives its lock over to a session's own watchdog that
// asks ([`ATTEND`]). It is no wake source: [`attended`] is what the Stop rules read.

use std::io::Write as _;
use std::path::{Path, PathBuf};

use serde_json::{json, Value};

use super::{CHECK_LOCK, WATCHDOG_LOCK};
use l7r_lane_facts::runner::{lock_held, runner_lives};
use l7r_text::names::lane_dir;

pub mod guard;

// The watchdog's log, in the lane's directory.
pub const LOG: &str = "watchdog.jsonl";
// What the stall watchdog's passes saw of it, beside the log: when it last ran (`up`) and when its being down was last said (`said`).
pub const SEEN: &str = "watchdog-seen.json";
// Set, and not blank, on a watchdog the stall watchdog started.
pub const UNATTENDED_VAR: &str = "L7R_WATCHDOG_UNATTENDED";
// The field, `true`, of such a one's lines in the log.
pub const UNATTENDED: &str = "unattended";
// The field, `true`, of a wake's line whose findings went to the desk's helper in place of the session.
pub const DESK: &str = "desk";
// How the watchdog opens the line of a wake that brings the GM news; the count of the session's turns lays it apart by this.
// PROCESS: COORDINATOR_KEPT_AWAKE.desk_answers_first
pub const NEWS: &str = "watchdog: news for the GM:";
// The event a session's own watchdog writes for the stand-in to end.
pub const ATTEND: &str = "attend";
// CONVENTION: how long it may be down before that is said, in seconds. A session's turn after a wake runs with it down by design;
// over ten days 16 of 725 such gaps ran past ten minutes, so a long turn is said about twice a day at most.
// PROCESS: `COORDINATOR_KEPT_AWAKE.watchdog_idle_wake`
pub const DOWN_S: f64 = 600.0;
// CONVENTION: how long until its being down is said again, in seconds.
// PROCESS: `COORDINATOR_KEPT_AWAKE.watchdog_idle_wake`
pub const AGAIN_S: f64 = 3600.0;

// The log's path under the git common directory `common`.
#[must_use]
pub fn log_path(common: &Path) -> PathBuf {
    lane_dir(common).join(LOG)
}

// The log's lines, a torn one skipped.
#[must_use]
pub fn lines(common: &Path) -> Vec<Value> {
    let text = std::fs::read_to_string(log_path(common)).unwrap_or_default();
    text.lines()
        .filter_map(|l| serde_json::from_str(l).ok())
        .collect()
}

// The log's newest line that `is`, read from its end: some 170 lines are written a day, and only the last ones are asked for.
#[must_use]
pub fn newest(common: &Path, is: &dyn Fn(&Value) -> bool) -> Option<Value> {
    let text = std::fs::read_to_string(log_path(common)).unwrap_or_default();
    text.lines()
        .rev()
        .filter_map(|l| serde_json::from_str(l).ok())
        .find(|l| is(l))
}

// The log's last lines, in its order, back to the first that is not one of `these`.
#[must_use]
pub fn tail(common: &Path, these: &dyn Fn(&Value) -> bool) -> Vec<Value> {
    let text = std::fs::read_to_string(log_path(common)).unwrap_or_default();
    let mut out: Vec<Value> = text
        .lines()
        .rev()
        .filter_map(|l| serde_json::from_str(l).ok())
        .take_while(|l| these(l))
        .collect();
    out.reverse();
    out
}

// One line appended to the log.
//
// # Errors
// The log that cannot be written, as a line naming it.
pub fn record(common: &Path, line: &Value) -> Result<(), String> {
    let path = log_path(common);
    std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&path)
        .and_then(|mut f| f.write_all(format!("{line}\n").as_bytes()))
        .map_err(|e| format!("watchdog: {}: {e}", path.display()))
}

// Whether the log's last start is a stand-in's.
#[must_use]
pub fn unattended(common: &Path) -> bool {
    newest(common, &|l| l["event"] == "start").is_some_and(|l| l[UNATTENDED] == true)
}

// Whether a watchdog that wakes its session runs: the lock held, and by no stand-in.
#[must_use]
pub fn attended(common: &Path) -> bool {
    lock_held(common, WATCHDOG_LOCK) && !unattended(common)
}

// A stop stands: the reason and the time of the stop `make watchdog-stop` recorded under `common`, where the log's last start or
// stop is that stop and no soft cap was set in `caps.json` under `caps` (its accounts' `set_at`) after it; none otherwise. A start
// (`make watchdog`, by hand) or a cap change lifts it. If the Stop's entry did not read it, it would start the watchdog again at
// the next turn end, and the watchdog would wake the session over free trees, though the soft cap lets no new work start.
#[must_use]
pub fn stop_standing(common: &Path, caps: Option<&Path>) -> Option<(String, f64)> {
    let last = newest(common, &|l| l["event"] == "start" || l["event"] == "stop")?;
    let at = last["t"].as_f64().unwrap_or_default();
    let caps = caps.and_then(|d| std::fs::read_to_string(d.join("caps.json")).ok());
    let caps: serde_json::Map<String, Value> = caps
        .and_then(|t| serde_json::from_str(&t).ok())
        .unwrap_or_default();
    let cap_set_after = caps.values().any(|c| {
        c.get("set_at")
            .and_then(Value::as_f64)
            .is_some_and(|s| s > at)
    });
    (last["event"] == "stop" && !cap_set_after)
        .then(|| (last["reason"].as_str().unwrap_or_default().to_owned(), at))
}

// What the passes saw ([`SEEN`]): when it last ran, when its being down was last said.
#[must_use]
pub fn seen(common: &Path) -> (Option<f64>, Option<f64>) {
    let text = std::fs::read_to_string(lane_dir(common).join(SEEN)).unwrap_or_default();
    let v: Value = serde_json::from_str(&text).unwrap_or_default();
    (v["up"].as_f64(), v["said"].as_f64())
}

// [`SEEN`] written; one that cannot be is written at the next pass.
pub fn see(common: &Path, up: Option<f64>, said: Option<f64>) {
    let line = json!({"up": up, "said": said});
    let _ = l7r_os::file_swap::put(&lane_dir(common).join(SEEN), line.to_string().as_bytes());
}

// Whether a runner of the lane lives: validation's or promotion's.
#[must_use]
pub fn lane_runs(common: &Path) -> bool {
    runner_lives(common) || lock_held(common, CHECK_LOCK)
}

// A watchdog that is down while the lane runs.
#[derive(Debug, PartialEq)]
pub struct Down {
    // Since when, as far as is known: the later of its log's last line and a pass's last sight of it.
    pub since: f64,
    // The stop that stands, its reason and time ([`stop_standing`]): it is said, as every absence is, and nothing is started over
    // it. A stop forgotten while the lane runs is as silent as a dead watchdog.
    pub stop: Option<(String, f64)>,
}

// The watchdog down at `now` (epoch seconds) for over [`DOWN_S`] while the lane runs, `caps` the soft cap's directory. None where it
// runs, or where nothing says it ever did.
#[must_use]
pub fn down(common: &Path, now: f64, caps: Option<&Path>) -> Option<Down> {
    if lock_held(common, WATCHDOG_LOCK) || !lane_runs(common) {
        return None;
    }
    let last = newest(common, &|l| l["t"].is_number()).and_then(|l| l["t"].as_f64());
    let since = [last, seen(common).0]
        .into_iter()
        .flatten()
        .reduce(f64::max)?;
    (now - since > DOWN_S).then(|| Down {
        since,
        stop: stop_standing(common, caps),
    })
}

#[cfg(test)]
mod tests;
