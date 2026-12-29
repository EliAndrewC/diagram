// PROCESS: `COORDINATOR_KEPT_AWAKE.watchdog_guarded`
//
// The watchdog's guard gone while the session lives. The guard (`karo_lane::lane_wake::watchdog::guard`) wakes the session where no
// watchdog runs, so with it gone a watchdog's death is unseen again; the watch looks at its lock at each check and says so.
//
// A clone where no guard ever ran has no lock file, and is not said: its session was started before the hook entry that runs one.

use std::cell::Cell;
use std::path::Path;

use karo_lane::lane_wake::watchdog::guard;
use karo_lane_facts::runner::lock_held;
use serde_json::json;

use super::{stall, stamp, state, Finding};

pub const KIND: &str = "guard-gone";

// The finding at `now`, `seen` when this watch last saw the guard (its own start at first) and `active` the session's last write:
// none within the guard's own bound of either, since a guard that spoke stands again only at the end of the turn it woke. Said
// again hourly.
#[must_use]
pub fn gone(common: &Path, seen: &Cell<f64>, now: f64, active: Option<f64>) -> Option<Finding> {
    if !karo_text::names::lane_dir(common)
        .join(guard::LOCK)
        .is_file()
    {
        return None;
    }
    if lock_held(common, guard::LOCK) {
        seen.set(now);
        return None;
    }
    let since = seen.get();
    let said = |l: &serde_json::Value| {
        l["t"].as_f64().is_some_and(|t| now - t < stall::AGAIN_S)
            && l["found"]
                .as_array()
                .is_some_and(|f| f.iter().any(|x| x["kind"] == KIND))
    };
    if now - since.max(active.unwrap_or(since)) < guard::DOWN_S
        || state::newest(common, &said).is_some()
    {
        return None;
    }
    Some(Finding {
        kind: KIND,
        line: format!(
            "watchdog: its guard (karo-hook WatchdogGuard) has not run since {} or before - with it gone nothing says this watchdog's own \
             death; this turn's end starts it",
            stamp(since)
        ),
        evidence: json!({"since": since}),
    })
}

#[cfg(test)]
mod tests;
