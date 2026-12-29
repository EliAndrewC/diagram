// The correctness tier's lines on the lane's log: its name, its lines written and read, and the lane's own lines without them.

use std::path::Path;

use serde_json::{json, Value};

use crate::log;

// Every line of the correctness tier carries this as its `tier`.
pub const TIER: &str = "check";

// What a snapshot is red in where it puts a task id on a second task line: its `run` line's red unit and its `owed` line's `why`.
pub const TAKEN: &str = "taken-ids";

// What a snapshot is red in where it closes a feature that owes what closing owes: its `run` line's red unit and its `owed` line's `why`.
pub const CLOSES: &str = "closing-owed";

// A line of the tier's: `tier` first, then `fields`.
pub fn line(common: &Path, event: &str, fields: &Value) -> Result<(), String> {
    let mut v = json!({ "tier": TIER });
    for (k, x) in fields.as_object().into_iter().flatten() {
        v[k] = x.clone();
    }
    log::append(common, &karo_gate_core::record::repo::utc_now(), event, &v)
}

// The tier's own lines of the lane's log.
#[must_use]
pub fn lines(common: &Path) -> Vec<Value> {
    log::read(common)
        .iter()
        .filter(|l| l["tier"] == TIER)
        .cloned()
        .collect()
}

// An I/O result on the lane's file `path`, its error said as the lane says one: `lane: <path>: <error>`.
pub fn at<T>(path: &Path, r: std::io::Result<T>) -> Result<T, String> {
    r.map_err(|e| format!("lane: {}: {e}", path.display()))
}

// The `why` of the repair entry of a red that is `develop`'s own and no change's. Older `eject` lines of the log hold it too.
pub const DEVELOP_RED: &str = "develop";

// The tier's line of a commit `make tier-carry` carried the tier past.
pub const EVENT: &str = "carried-past";

// The lane's own lines of `all`, the correctness tier's left out, so that the start and stop of the tier's runner are never read
// as the lane runner's.
#[must_use]
pub fn lane_only(all: &[Value]) -> Vec<Value> {
    all.iter().filter(|l| l["tier"] != TIER).cloned().collect()
}

#[cfg(test)]
mod tests;
