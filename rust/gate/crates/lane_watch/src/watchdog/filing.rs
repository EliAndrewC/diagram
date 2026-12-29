// A finding whose only answer is a filing wakes nobody. It carries what is to be filed ([`FILE`] in its evidence); each filing is left for
// promotion's runner (`karo_lane_facts::watch_filing`) at the check that finds it, the session idle or at work, and an [`EVENT`] line of the
// watchdog's log holds the finding, as a wake's line would, so that what was found is not found again.
//
// PROCESS: COORDINATOR_KEPT_AWAKE.filing_wakes_nobody

use std::path::Path;

use karo_lane_facts::watch_filing::Filing;
use serde_json::{json, Value};

use super::{record, said, stamp, Finding};

// The log's line of the filings left for the runner.
pub const EVENT: &str = "filing";
// Where a finding's evidence holds its filings.
const FILE: &str = "file";

// `evidence` with the filings `all`.
#[must_use]
pub fn with(mut evidence: Value, all: &[Filing]) -> Value {
    evidence[FILE] = all.iter().map(Filing::json).collect();
    evidence
}

// The filings the finding `f` carries.
#[must_use]
pub fn of(f: &Finding) -> Vec<Filing> {
    let all = f.evidence[FILE].as_array().into_iter().flatten();
    all.filter_map(Filing::of).collect()
}

// Leaves the filings of `found` for the runner at `now`, and gives the findings that carry none, which are the session's. One whose filings
// could not all be written gets no line, so the next check finds it again.
//
// # Errors
// The watchdog's log could not be written.
pub fn left(common: &Path, now: f64, found: Vec<Finding>) -> Result<Vec<Finding>, String> {
    let (mut to_file, rest): (Vec<_>, Vec<_>) = found.into_iter().partition(|f| !of(f).is_empty());
    to_file.retain(|f| of(f).iter().all(|one| one.keep(common).is_ok()));
    if !to_file.is_empty() {
        for f in &mut to_file {
            f.evidence[FILE] = json!(of(f).len());
        }
        let line = json!({"utc": stamp(now), "t": now, "event": EVENT, "found": said(&to_file)});
        record(common, &line)?;
    }
    Ok(rest)
}
