// WHAT IS ASKED OF AN AGENT AFTER A PROCESS CHANGE HAS LANDED, on its way there and back. `make process-looks` (`asking.rs`) writes what is to
// be asked, the coordinator's watchdog (`lane_watch`'s `watchdog/looks/asked.rs`) starts the agent and notes its end, and the next `make
// process-looks` takes the answers. Each asking is one file in the lane's directory, written by one side at a time as its `state` says.
// PROCESS: DECISION_REMEASURED_AT_TRIGGER.unmeasured_asked_daily

use std::path::Path;

use serde_json::{json, Value};

// The hand fixes whose rule is to be judged, the landed speed-ups whose sum is, the day's question of what nobody measured, and the figures left to a person to read.
pub const HAND: &str = "looks-hand.json";
pub const SUMS: &str = "looks-sums.json";
pub const DAY: &str = "looks-day.json";
pub const READ: &str = "looks-read.json";
pub const ALL: [&str; 4] = [HAND, SUMS, DAY, READ];

// Laid down by `make process-looks`, for the watchdog to start an agent on; then its agent at work; then its end, to be read.
pub const ASKED: &str = "asked";
pub const RUNNING: &str = "running";
pub const ENDED: &str = "ended";
// Read, and nothing open.
pub const IDLE: &str = "idle";

// The asking kept as `name`; null where there is none or it does not read.
#[must_use]
pub fn read(common: &Path, name: &str) -> Value {
    let at = karo_text::names::lane_dir(common).join(name);
    let text = std::fs::read_to_string(at).unwrap_or_default();
    serde_json::from_str(&text).unwrap_or(Value::Null)
}

// Keeps `v` as the asking `name`, the old one replaced whole.
//
// # Errors
// The file could not be written.
pub fn write(common: &Path, name: &str, v: &Value) -> Result<(), String> {
    let dir = karo_text::names::lane_dir(common);
    let tmp = dir.join(format!("{name}.tmp"));
    std::fs::create_dir_all(&dir)
        .and_then(|()| std::fs::write(&tmp, v.to_string()))
        .and_then(|()| std::fs::rename(&tmp, dir.join(name)))
        .map_err(|e| format!("{name}: {e}"))
}

// `v` moved to `state` at `now`, with the fields `more`.
#[must_use]
pub fn moved(v: &Value, state: &str, now: f64, more: &[(&str, Value)]) -> Value {
    let mut v = v.clone();
    v["state"] = json!(state);
    v["t"] = json!(now);
    for (key, x) in more {
        v[*key] = x.clone();
    }
    v
}
