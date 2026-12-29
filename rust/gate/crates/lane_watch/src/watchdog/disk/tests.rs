// The disk sweep missing is a finding past its bound, once and then hourly.

use karo_os::tempdir::TempDir;
use serde_json::json;

use super::{found, KIND, STALE_S};

const HOUR: f64 = 3600.0;

// Asserts DISK_SWEPT_BY_AGE.swept_hourly.
#[test]
fn no_sweep_ended_within_the_bound_is_said_once_an_hour_until_one_ends() {
    let common = TempDir::new("watchdog-disk");
    let now = karo_os::iso::parse("2026-12-24T18:00:00Z").unwrap();
    let ask = |log: &[_], at| found(&common, log, at, STALE_S, HOUR);
    let none = ask(&[], now).unwrap();
    assert!(none.line.contains("no disk sweep is recorded"));
    let said = json!({"event": "wake", "found": [{"kind": KIND, "evidence": none.evidence}]});
    assert_eq!(ask(std::slice::from_ref(&said), now), None);
    assert!(ask(&[said], now + HOUR).is_some());
    // the record's last line that reads counts
    std::fs::create_dir_all(common.join("karo-lane")).unwrap();
    let record = common.join("karo-lane/disk-sweep.jsonl");
    std::fs::write(&record, "{\"utc\":\"2026-12-24T16:00:00Z\"}\n{}\ntorn\n").unwrap();
    assert_eq!(ask(&[], now), None);
    let late = ask(&[], now + HOUR).unwrap().line;
    assert!(late.contains("for 3 hours (the last at 2026-12-24T16:00:00Z)"));
}

// Asserts DISK_SWEPT_BY_AGE.swept_hourly.
#[test]
fn a_sweep_that_started_and_never_ended_is_said_once_its_time_is_up() {
    let common = TempDir::new("watchdog-disk-died");
    let at = |t: &str| karo_os::iso::parse(&format!("2026-12-24T{t}Z")).unwrap();
    let write = |lines: &[serde_json::Value]| {
        let text: String = lines.iter().map(|l| format!("{l}\n")).collect();
        std::fs::create_dir_all(common.join("karo-lane")).unwrap();
        std::fs::write(common.join("karo-lane/disk-sweep.jsonl"), text).unwrap();
    };
    let ask = |log: &[_], t| found(&common, log, t, STALE_S, HOUR);
    let start = |t: &str, pid: u32| json!({"started": format!("2026-12-24T{t}Z"), "pid": pid, "limit": 1800.0});
    let end = json!({"utc": "2026-12-24T22:55:28Z"});
    // an hour after the last end, which the bound alone would pass over
    write(&[end.clone(), start("23:47:20", 7)]);
    assert_eq!(ask(&[], at("23:55:00")), None);
    let dead = ask(&[], at("23:58:00") + 1800.0).unwrap();
    assert!(dead
        .line
        .contains("started at 2026-12-24T23:47:20Z never ended"));
    assert!(dead.line.contains("30 minutes at most"), "{}", dead.line);
    let said = json!({"event": "wake", "found": [{"kind": KIND, "evidence": dead.evidence}]});
    assert_eq!(ask(&[said], at("23:58:00") + 1800.0), None);
    // another's line closes nothing, and a start not yet out of time hides none
    write(&[end.clone(), start("23:00:00", 7), start("23:40:00", 8)]);
    let line = ask(&[], at("23:45:00")).unwrap().line;
    assert!(line.contains("started at 2026-12-24T23:00:00Z"));
    // its own end, a later sweep's end, or its giving up does
    let own = json!({"utc": "2026-12-24T23:10:00Z", "started": "2026-12-24T23:00:00Z", "pid": 7});
    let gave = json!({"started": "2026-12-24T23:00:00Z", "pid": 7, "refused": "the lock is held"});
    for last in [own, json!({"utc": "2026-12-24T23:20:00Z"}), gave] {
        write(&[end.clone(), start("23:00:00", 7), last]);
        assert_eq!(ask(&[], at("23:45:00")), None);
    }
    // the last is the giving up: past the bound its reason is said
    let line = ask(&[], at("23:45:00") + 3.0 * HOUR).unwrap().line;
    assert!(line.contains("no disk sweep has ended for 4 hours"));
    assert!(line.contains("gave up: the lock is held"), "{line}");
}
