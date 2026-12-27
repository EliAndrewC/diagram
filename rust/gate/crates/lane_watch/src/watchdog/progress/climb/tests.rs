// A stage's usual time held against a week before, on made lines of the lane's log.

use serde_json::{json, Value};

use super::{climb, found, CLIMB, DAY_S};
use crate::watchdog::progress::{CHECK, LAND};

const NOW: f64 = 1_798_000_000.0;

// `n` green batches of `minutes` carrying `changes` each, the last ended `days` before `NOW` and the others an hour apart before it.
fn batches(days: f64, n: u32, minutes: f64, changes: usize) -> Vec<Value> {
    (0..n)
        .flat_map(|i| {
            let id = format!("lane-{days}-{i}");
            let end = NOW - days * DAY_S - f64::from(i) * 3600.0;
            [
                json!({"event": "batch", "batch": id, "changes": vec!["c"; changes]}),
                json!({"event": "landed", "batch": id, "landed": ["c"], "minutes": minutes,
                    "utc": crate::watchdog::stamp(end)}),
            ]
        })
        .collect()
}

fn both(before: Vec<Value>, last: Vec<Value>) -> Vec<Value> {
    before.into_iter().chain(last).collect()
}

// The same lines as promotion writes them.
fn promotion(lines: &[Value]) -> Vec<Value> {
    let as_check = |l: &Value| {
        let start = l["event"] == "batch";
        json!({"tier": "check", "event": if start { "snapshot" } else { "run" }, "id": l["batch"], "changes": l["changes"],
            "minutes": l["minutes"], "utc": l["utc"], "code": 0, "red": []})
    };
    lines.iter().map(as_check).collect()
}

// Catches a climb of days that no line says, each run being near the one before it; and one said without its two figures.
// Asserts COORDINATOR_KEPT_AWAKE.slow_climb_told.
#[test]
fn a_stage_slower_than_a_week_before_is_said_with_both_figures() {
    let lines = both(batches(7.0, 6, 5.0, 2), batches(0.1, 6, 20.0, 4));
    let f = climb(&lines, &[], &LAND, NOW).unwrap();
    assert_eq!((f.kind, &f.evidence["check"]), (CLIMB, &json!(false)));
    let said = "validation's batch's usual time has climbed: 20.0 minutes, 5.0 a change, 4.0 change(s) a run, over 6 green runs in the last \
        day, where a week before it was 5.0 minutes, 2.5 a change, 2.0 change(s) a run, over 6 green runs";
    assert!(f.line.contains(said), "{}", f.line);
    let kinds = |l: &[Value]| -> Vec<Value> {
        let all = found(l, &[], NOW).into_iter();
        all.map(|f| f.evidence["check"].clone()).collect()
    };
    assert_eq!(kinds(&lines), [json!(false)]);
    assert_eq!(kinds(&promotion(&lines)), [json!(true)]);
}

// Catches promotion told as slower because each run carries more, which the GM ruled out on 2026-12-26.
// Asserts COORDINATOR_KEPT_AWAKE.slow_climb_told.
#[test]
fn a_run_longer_only_by_the_changes_it_carries_is_no_climb() {
    let lines = promotion(&both(batches(7.0, 6, 5.0, 2), batches(0.1, 6, 20.0, 8)));
    assert!(climb(&lines, &[], &CHECK, NOW).is_none());
}

// Catches a wake for noise: too few runs on either side, a growth of seconds, one under the share, and runs whose start names no change or whose end
// was red.
// Asserts COORDINATOR_KEPT_AWAKE.slow_climb_told.
#[test]
fn a_small_growth_or_too_few_runs_says_nothing() {
    let quiet = |before, last| assert!(found(&both(before, last), &[], NOW).is_empty());
    quiet(batches(7.0, 4, 5.0, 1), batches(0.1, 6, 20.0, 1));
    quiet(batches(7.0, 6, 5.0, 1), batches(0.1, 4, 20.0, 1));
    quiet(batches(7.0, 6, 0.1, 1), batches(0.1, 6, 2.0, 1));
    quiet(batches(7.0, 6, 10.0, 1), batches(0.1, 6, 14.0, 1));
    quiet(batches(7.0, 6, 5.0, 1), batches(0.1, 6, 20.0, 0));
    // the runs of three days ago are of neither time
    quiet(batches(3.0, 6, 5.0, 1), batches(0.1, 6, 20.0, 1));
    let mut red = batches(0.1, 6, 20.0, 1);
    for l in &mut red {
        l["landed"] = json!([]);
    }
    quiet(batches(7.0, 6, 5.0, 1), red);
}

// Catches a climb said at every check of the watchdog while it stands, and one that goes on growing after it was said and is not said again.
// Asserts COORDINATOR_KEPT_AWAKE.slow_climb_told.
#[test]
fn a_climb_is_said_once_a_week_unless_it_grows_again() {
    let lines = both(batches(7.0, 6, 5.0, 1), batches(0.1, 6, 20.0, 1));
    let said = |days: f64, median: f64, check: bool| {
        let e = json!({"at": NOW - days * DAY_S, "median": median, "check": check});
        vec![json!({"event": "wake", "found": [{"kind": CLIMB, "evidence": e}]})]
    };
    let again = |log: &[Value]| climb(&lines, log, &LAND, NOW).is_some();
    let own = climb(&lines, &[], &LAND, NOW).unwrap();
    let woke = json!({"event": "wake", "found": [{"kind": own.kind, "evidence": own.evidence}]});
    assert!(!again(&[woke]));
    assert!(!again(&said(6.0, 14.0, false)));
    assert!(again(&said(6.0, 13.0, false)));
    assert!(again(&said(8.0, 20.0, false)));
    assert!(again(&said(1.0, 20.0, true)));
}
