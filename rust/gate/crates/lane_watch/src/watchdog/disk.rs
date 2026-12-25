// PROCESS: DISK_SWEPT_BY_AGE.swept_hourly
// The hourly disk sweep missing: a finding where no sweep has ended for [`STALE_S`]. The runners start one each hour
// (`rust/gate/crates/lane_dispatch/src/dispatch/disk.rs`), and without this the disk would fill with nothing said. Each sweep records its
// start, with the seconds it may take, and then its end or why it gave up. A start with neither once those seconds are past is a sweep that
// died, and is said at once. Either is said once and then hourly, as the stalls are ([`super::stall`]).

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

// When the last sweep in `lines` ended, by the last line that gives an end; None where none does.
fn ended(lines: &[Value]) -> Option<f64> {
    lines
        .iter()
        .rev()
        .find_map(|l| l7r_base::iso::parse(l["utc"].as_str()?))
}

// The last sweep in `lines` that died, as its start and the seconds it had: begun after `last`, the last end, with no later line of its own
// and its time up at `now`.
fn died(lines: &[Value], last: Option<f64>, now: f64) -> Option<(f64, f64)> {
    lines.iter().enumerate().rev().find_map(|(i, l)| {
        let start = l7r_base::iso::parse(l["started"].as_str()?)?;
        let limit = l["limit"].as_f64()?;
        let closed = lines[i + 1..]
            .iter()
            .any(|e| e["started"] == l["started"] && e["pid"] == l["pid"]);
        let stands = !closed && last.is_none_or(|t| start > t) && now - start >= limit;
        stands.then_some((start, limit))
    })
}

// The finding at `now`, where a sweep begun since the last end died, or `bound` seconds have passed since that end, and `log`, the
// watchdog's, has not said it in this period of `again` seconds. With no sweep recorded it stands from the first.
#[must_use]
pub fn found(common: &Path, log: &[Value], now: f64, bound: f64, again: f64) -> Option<Finding> {
    let lines = record(common);
    let last = ended(&lines);
    let died = died(&lines, last, now);
    let (since, bound) = died.unwrap_or((last.unwrap_or(0.0), bound));
    let key = stall::key(since, stall::period(since, now, bound, again)?);
    if stall::said(log, KIND, &key) {
        return None;
    }
    let mut when = match (died, last) {
        (Some((start, limit)), _) => {
            let (at, minutes) = (super::stamp(start), limit / 60.0);
            format!("the disk sweep started at {at} never ended, and takes {minutes:.0} minutes at most: it was killed, or hangs")
        }
        (None, None) => "no disk sweep is recorded".to_owned(),
        (None, Some(t)) => {
            let (hours, at) = ((now - t) / 3600.0, super::stamp(t));
            format!("no disk sweep has ended for {hours:.0} hours (the last at {at})")
        }
    };
    if let Some(why) = lines.last().and_then(|l| l["refused"].as_str()) {
        when += &format!("; the last to start gave up: {why}");
    }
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
