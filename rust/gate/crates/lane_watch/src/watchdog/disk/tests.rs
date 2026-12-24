// The disk sweep missing is a finding past its bound, once and then hourly.

use l7r_base::tempdir::TempDir;
use serde_json::json;

use super::{found, KIND, STALE_S};

const HOUR: f64 = 3600.0;

// Asserts DISK_SWEPT_BY_AGE.swept_hourly.
#[test]
fn no_sweep_ended_within_the_bound_is_said_once_an_hour_until_one_ends() {
    let common = TempDir::new("watchdog-disk");
    let now = l7r_base::iso::parse("2026-12-24T18:00:00Z").unwrap();
    let ask = |log: &[_], at| found(&common, log, at, STALE_S, HOUR);
    let none = ask(&[], now).unwrap();
    assert!(none.line.contains("no disk sweep is recorded"));
    let said = json!({"event": "wake", "found": [{"kind": KIND, "evidence": none.evidence}]});
    assert_eq!(ask(std::slice::from_ref(&said), now), None);
    assert!(ask(&[said], now + HOUR).is_some());
    // the record's last line that reads counts
    std::fs::create_dir_all(common.join("l7r-lane")).unwrap();
    let record = common.join("l7r-lane/disk-sweep.jsonl");
    std::fs::write(&record, "{\"utc\":\"2026-12-24T16:00:00Z\"}\n{}\ntorn\n").unwrap();
    assert_eq!(ask(&[], now), None);
    let late = ask(&[], now + HOUR).unwrap().line;
    assert!(
        late.contains("for 3 hours (the last at 2026-12-24T16:00:00Z)"),
        "{late}"
    );
}
