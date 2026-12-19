// THE CORRECTNESS TIER'S LINES ON THE LANE'S LOG (494 T35, moved down from `snapshot.rs`): its name, its lines written and read, and
// the lane's own lines without them.

use std::path::Path;

use serde_json::{json, Value};

use crate::log;

// Every line of the correctness tier carries this as its `tier`.
pub const TIER: &str = "check";

// A snapshot's red where it puts a task id on a second task line (464 T131): its `run` line's red unit and its `owed` line's `why`.
pub const TAKEN: &str = "taken-ids";

// A line of the tier's: `tier` first, then `fields`.
pub fn line(common: &Path, event: &str, fields: &Value) -> Result<(), String> {
    let mut v = json!({ "tier": TIER });
    for (k, x) in fields.as_object().into_iter().flatten() {
        v[k] = x.clone();
    }
    log::append(common, &l7r_gate_core::record::repo::utc_now(), event, &v)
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

// The `why` of a red that is `develop`'s own (the module's doc, step 4): its one repair entry's (`eject` lines' too before 468 T156).
pub const DEVELOP_RED: &str = "develop";

// The tier's line of a commit `make tier-carry` carried the tier past.
pub const EVENT: &str = "carried-past";

// The lane's own lines of `all`: the correctness tier's (`"tier": "check"`, 461 T135) left out, so its runner's `start` and `stop`
// lines are never read as the lane runner's death or restart. Its `owed` lines still wake the wait, read past the mark whole.
#[must_use]
pub fn lane_only(all: &[Value]) -> Vec<Value> {
    all.iter().filter(|l| l["tier"] != TIER).cloned().collect()
}

#[cfg(test)]
mod tests;
