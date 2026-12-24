// PROCESS: DISK_SWEPT_BY_AGE.swept_hourly
// The hourly disk sweep missing: a finding where no sweep has ended for [`STALE_S`]. The runners start one each hour
// (`rust/gate/crates/lane_dispatch/src/dispatch/disk.rs`), and a sweep that is never started, or is killed each time before its end, writes
// no line, so without this the disk would fill with nothing said. It is said once and then hourly, as the stalls are ([`super::stall`]).

use std::path::Path;

use serde_json::{json, Value};

use super::{stall, Finding};

pub mod filling;

// GUESS knob (`LANE_WATCHDOG_DISK_S`): three hours, so three sweeps missed.
// PROCESS: DISK_SWEPT_BY_AGE.swept_hourly
pub const STALE_S: f64 = 10_800.0;
pub const STALE_KNOB: &str = "LANE_WATCHDOG_DISK_S";
// The finding's kind in the watchdog's log.
pub const KIND: &str = "disk-unswept";

// The lines of the sweeps' record under `common` that read, in order; none where there is no record.
fn record(common: &Path) -> Vec<Value> {
    let record = l7r_base::names::lane_dir(common).join(l7r_base::names::DISK_SWEEP);
    let text = std::fs::read_to_string(record).unwrap_or_default();
    text.lines()
        .filter_map(|l| serde_json::from_str(l).ok())
        .collect()
}

// When the last sweep under `common` ended, by its record's last line that gives a time; None where none does.
fn ended(common: &Path) -> Option<f64> {
    let lines = record(common);
    lines
        .iter()
        .rev()
        .find_map(|l| l7r_base::iso::parse(l["utc"].as_str()?))
}

// The finding at `now`, where `bound` seconds have passed since the last sweep's end and `log`, the watchdog's, has not said it in this
// period of `again` seconds. With no sweep recorded it stands from the first.
#[must_use]
pub fn found(common: &Path, log: &[Value], now: f64, bound: f64, again: f64) -> Option<Finding> {
    let last = ended(common);
    let since = last.unwrap_or(0.0);
    let key = stall::key(since, stall::period(since, now, bound, again)?);
    if stall::said(log, KIND, &key) {
        return None;
    }
    let when = last.map_or_else(
        || "no disk sweep is recorded".to_owned(),
        |t| {
            let (hours, at) = ((now - t) / 3600.0, super::stamp(t));
            format!("no disk sweep has ended for {hours:.0} hours (the last at {at})")
        },
    );
    Some(Finding {
        kind: KIND,
        line: format!(
            "watchdog: {when} - the runners start one each hour: make lane shows whether one lives, make disk-sweep lists what a sweep \
             would take, make disk-sweep DRY=0 sweeps now"
        ),
        evidence: json!({"key": key}),
    })
}

#[cfg(test)]
mod tests;
