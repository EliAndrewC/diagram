//! Feature 464 T04: the correctness tier's `Phase` lines booked as a category of their own, minutes only.

use serde_json::json;

use super::super::super::events::{ts, Event};
use super::tier::{check_tier, is_tier, CHECK_TIER};
use super::Ledger;

fn phase(make: &str, t0: &str, t1: &str) -> Event {
    json!({"ev": "Phase", "src": "rust", "step": "test", "t0": format!("2026-11-29T{t0}Z"), "t1": format!("2026-11-29T{t1}Z"), "make": make})
        .as_object()
        .unwrap()
        .clone()
}

fn t(hms: &str) -> f64 {
    ts(&format!("2026-11-29T{hms}Z")).unwrap()
}

#[test]
fn the_correctness_tiers_lines_are_one_category_of_minutes_their_spans_unioned_never_blocking() {
    let aside = vec![
        phase("check-tier", "06:00:00", "06:01:00"),
        // nested and overlapping: counted once
        phase("check-tier", "06:00:10", "06:00:20"),
        phase("check-tier", "06:00:50", "06:01:30"),
        // apart, and cut at the window's end
        phase("check-tier", "06:05:00", "06:20:00"),
        // another goal's, and a line with no span
        phase("rust-test", "06:02:00", "06:04:00"),
        json!({"ev": "Phase", "make": "check-tier"})
            .as_object()
            .unwrap()
            .clone(),
    ];
    let mut l = Ledger::default();
    check_tier(&mut l, &aside, (t("06:00:00"), t("06:10:00")));
    let key = ("-".to_owned(), CHECK_TIER.to_owned());
    let c = l.cells[&(key.clone(), CHECK_TIER.to_owned(), String::new())];
    assert!((c.min - 390.0).abs() < 1e-6, "{}", c.min);
    assert!(c.block.abs() < f64::EPSILON);
    assert!(is_tier(&key));
    // nothing inside the window books nothing
    let mut none = Ledger::default();
    check_tier(&mut none, &aside, (t("07:00:00"), t("08:00:00")));
    assert!(none.cells.is_empty());
}

fn wait(t0: &str, t1: &str) -> Event {
    let mut p = phase("check-tier", t0, t1);
    p.insert("step".to_owned(), json!("slot-wait"));
    p
}

#[test]
fn the_correctness_tiers_slot_waits_are_booked_as_waiting_on_a_build_slot_the_rest_its_own_category(
) {
    use super::super::super::where_time::columns::SLOT_WAIT;
    // 472 T35: the tier's 528.0 min of `slot-wait` lines over 2026-12-02T06:00Z-12-03T06:00Z were booked inside its own category
    let aside = vec![
        phase("check-tier", "06:00:00", "06:02:00"),
        // a wait inside a build step, and two waits side by side: the waits' union 90 s, the rest 120 + 30 - 60 = 90 s
        wait("06:00:00", "06:01:00"),
        wait("06:02:00", "06:02:30"),
        wait("06:02:10", "06:02:30"),
    ];
    let mut l = Ledger::default();
    check_tier(&mut l, &aside, (t("06:00:00"), t("06:10:00")));
    let key = ("-".to_owned(), CHECK_TIER.to_owned());
    let tier = l.cells[&(key.clone(), CHECK_TIER.to_owned(), String::new())];
    let waits = l.cells[&(key, SLOT_WAIT.to_owned(), String::new())];
    assert!((tier.min - 60.0).abs() < 1e-6, "{}", tier.min);
    assert!((waits.min - 90.0).abs() < 1e-6, "{}", waits.min);
    assert!(waits.block.abs() < f64::EPSILON);
}
