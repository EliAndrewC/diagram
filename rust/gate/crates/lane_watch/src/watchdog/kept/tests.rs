// What is kept without a wake, and the news for the GM once it has waited its time.

use karo_lane::owed_due::news as list;
use karo_os::tempdir::TempDir;
use serde_json::{json, Value};

use super::super::{lines, looks, stall, Finding};
use super::{due, left, tally, NEWS};

const T0: f64 = 1_000_000.0;

fn world(tag: &str) -> TempDir {
    let d = TempDir::new(tag);
    std::fs::create_dir_all(karo_text::names::lane_dir(&d)).unwrap();
    d
}

fn finding(kind: &'static str) -> Finding {
    Finding {
        kind,
        line: format!("watchdog: {kind}"),
        evidence: json!({"key": "k"}),
    }
}

// Would catch the four wakes of 2026-12-28 that asked for nothing, a finding of another kind kept from the session, and one kept again at
// each check.
// Asserts COORDINATOR_KEPT_AWAKE.asks_nothing_kept.
#[test]
fn what_asks_nothing_is_logged_once_and_the_rest_goes_on() {
    let d = world("kept-left");
    let all = [looks::DAMAGE, super::super::guard::KIND, "pick"].map(finding);
    let rest = left(&d, T0, all.to_vec()).unwrap();
    assert_eq!(rest.len(), 1);
    assert_eq!(rest[0].kind, "pick");
    assert!(left(&d, T0, rest).unwrap().len() == 1);
    let log = lines(&d);
    assert_eq!(log.len(), 1);
    assert_eq!(
        (&log[0]["event"], log[0]["found"].as_array().unwrap().len()),
        (&json!("kept"), 2)
    );
    assert!(stall::said(&log, looks::DAMAGE, "k"));
    let [kept, late] = tally(&d, &log, T0, T0);
    assert!(kept.contains("KEPT 2 "), "{kept}");
    assert!(late.contains("NEWS LATE 0 "), "{late}");
    assert!(tally(&d, &log, T0 + 1.0, T0)[0].contains("KEPT 0 "));
}

// Would catch a guard gone that nobody is ever woken over, whose watchdog may then die unseen; and one that wakes at once, as at 13:34Z.
// Asserts COORDINATOR_KEPT_AWAKE.asks_nothing_kept, COORDINATOR_KEPT_AWAKE.watchdog_guarded.
#[test]
fn a_guard_no_turn_started_in_an_hour_wakes_the_session() {
    use super::super::guard;
    let d = world("kept-guard");
    std::fs::write(
        karo_text::names::lane_dir(&d).join(karo_lane::lane_wake::watchdog::guard::LOCK),
        "",
    )
    .unwrap();
    let seen = std::cell::Cell::new(T0);
    let at = |t: f64| {
        guard::gone(&d, &seen, T0 + t, None)
            .into_iter()
            .collect::<Vec<_>>()
    };
    let first = at(200.0);
    assert_eq!(first.len(), 1);
    assert!(left(&d, T0 + 200.0, first).unwrap().is_empty());
    assert!(at(3_000.0).is_empty());
    assert_eq!(left(&d, T0 + 3_900.0, at(3_900.0)).unwrap().len(), 1);
}

// Would catch news that wakes before its time, one wake for each piece, a wake at every check until it is told, and news never said again.
// Asserts COORDINATOR_KEPT_AWAKE.asks_nothing_kept.
// Asserts GM_ESCALATIONS_FILTERED.gm_news_kept.
#[test]
fn news_wakes_once_all_together_when_the_first_is_due() {
    let d = world("kept-due");
    let (t0, tell) = (1_000_000, list::TELL_S);
    list::keep(&d, t0, "the map is up", false).unwrap();
    list::keep(&d, t0 + 7_200, "builds are slower", false).unwrap();
    let hours = |h: f64| T0 + h * 3600.0;
    assert!(due(&d, hours(3.9)).is_none());
    let found = due(&d, hours(4.1)).unwrap();
    assert_eq!(found.kind, NEWS);
    assert_eq!(
        found.line,
        "watchdog: news for the GM: the map is up\nwatchdog: news for the GM: builds are slower"
    );
    let wake: Value =
        json!({"t": hours(4.1), "event": "wake", "found": [{"kind": NEWS, "line": found.line}]});
    super::super::record(&d, &wake).unwrap();
    assert!(due(&d, hours(6.5)).is_none());
    assert!(due(&d, hours(8.2)).is_some());
    assert_eq!(tell, 14_400);
}
