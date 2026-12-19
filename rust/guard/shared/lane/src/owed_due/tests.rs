// The due rule moved from the escalation guard's `owed.rs` (its own tests still pin it there) and the open items due at a moment.

use serde_json::json;

use super::{due, due_open, stamp, utc_offset_hours, FILE};
use l7r_base::tempdir::TempDir;

#[test]
fn a_date_is_the_gm_s_and_a_time_is_utc() {
    assert_eq!(utc_offset_hours(), -5);
    let day = json!({"when": "1970-01-02"});
    assert!(!due(&day, 86_400 + 4 * 3600) && due(&day, 86_400 + 5 * 3600));
    let timed = json!({"when": "1970-01-02T00:30"});
    assert!(due(&timed, 86_400 + 1800) && !due(&timed, 86_400 + 1799));
    assert!(!due(&json!({"when": "after T12 lands"}), 9_999_999_999));
    assert_eq!(stamp(86_400 + 61), "1970-01-02T00:01:01Z");
}

// The knob `L7R_OWED_UTC_OFFSET_HOURS` moves the GM's clock; a value that is no number leaves the convention's -5.
#[test]
fn the_offset_knob_overrides_and_a_bad_value_keeps_the_convention() {
    l7r_base::env::set("L7R_OWED_UTC_OFFSET_HOURS", "0");
    assert_eq!(utc_offset_hours(), 0);
    assert!(due(&json!({"when": "1970-01-02"}), 86_400));
    l7r_base::env::set("L7R_OWED_UTC_OFFSET_HOURS", "east");
    assert_eq!(utc_offset_hours(), -5);
}

#[test]
fn the_open_due_items_by_their_line_numbers() {
    let t = TempDir::new("owed-due-open");
    let rows = [
        json!({"note": "a", "when": "1970-01-01T00:10", "state": "open"}).to_string(),
        "not json".to_owned(),
        json!({"note": "b", "when": "1970-01-01T00:10", "state": "done"}).to_string(),
        json!({"note": "c", "when": "1970-01-01T00:30", "state": "open"}).to_string(),
        json!({"note": "d", "when": "when the lane lands", "state": "open"}).to_string(),
    ];
    std::fs::write(t.path().join(FILE), rows.join("\n") + "\n").unwrap();
    assert_eq!(
        due_open(t.path(), 600),
        vec![(1, "#1 a (when: 1970-01-01T00:10)".to_owned())]
    );
    let ids: Vec<usize> = due_open(t.path(), 1800)
        .into_iter()
        .map(|(i, _)| i)
        .collect();
    assert_eq!(ids, vec![1, 4]);
    assert!(due_open(&t.path().join("none"), 1800).is_empty());
    // 477 T385: every open item, due or waiting on an event
    assert_eq!(super::open_ids(t.path()), vec![1, 4, 5]);
    assert!(super::open_ids(&t.path().join("none")).is_empty());
}

// 489 T54: the watchdog's reading - an item due by its date, its line alone, or by a condition that holds, its evidence said.
#[test]
fn the_held_items_by_date_or_by_a_condition_that_holds() {
    let t = TempDir::new("owed-held-open");
    let rows = [
        json!({"note": "a", "when": "1970-01-01T00:10", "state": "open"}).to_string(),
        json!({"note": "b", "when": "batch:lane-584", "state": "open"}).to_string(),
        json!({"note": "c", "when": "batch:lane-585", "state": "open"}).to_string(),
        json!({"note": "d", "when": "batch:lane-584", "state": "done"}).to_string(),
    ];
    std::fs::write(t.path().join(FILE), rows.join("\n") + "\n").unwrap();
    let lane = l7r_base::names::lane_dir(t.path());
    std::fs::create_dir_all(&lane).unwrap();
    let landed = json!({"event": "landed", "batch": "lane-584", "utc": "2026-12-18T13:49:48Z", "landed": ["x"], "ejected": []});
    std::fs::write(lane.join(l7r_base::names::LANE_LOG), format!("{landed}\n")).unwrap();
    let b = "#2 b (when: batch:lane-584) - batch lane-584 landed at 2026-12-18T13:49:48Z (1 landed, 0 ejected)";
    let want = vec![
        (1, "#1 a (when: 1970-01-01T00:10)".to_owned()),
        (2, b.to_owned()),
    ];
    assert_eq!(super::held_open(t.path(), 600), want);
    // the lane-wait's own step asks the dates alone
    assert_eq!(due_open(t.path(), 600), want[..1]);
}
