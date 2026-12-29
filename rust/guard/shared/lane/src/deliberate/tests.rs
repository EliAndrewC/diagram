// A deliberate stop: a recorded lane hold is read, said in one line, and reminded of once past its bound.

use super::{
    bound, due, gms, held, line, line_due, remind_once, reminded_path, Tier, REMIND_KNOB, REMIND_S,
    SAID_AGAIN_S,
};
use crate::lane_hold::{self, Hold, Standing};
use crate::lane_wake::Reading;
use karo_os::tempdir::TempDir;
use std::path::Path;

// A hold placed at `utc`, `waiting` hand-ins under it; its reading lives as long as the test's process.
fn standing(utc: &str, age_s: Option<f64>, waiting: usize) -> Standing<'static> {
    let hold = Hold {
        utc: utc.to_owned(),
        reason: "the GM's wind-down".to_owned(),
        who: "the coordinator".to_owned(),
        wind_down: false,
    };
    Standing {
        said: format!("by {}: {}", hold.who, hold.reason),
        hold,
        age_s,
        reading: Box::leak(Box::new(Reading::waited(waiting))),
    }
}

// Asserts COORDINATOR_KEPT_AWAKE.deliberate_stop.
#[test]
fn a_recorded_hold_is_a_deliberate_stop_and_a_pause_is_not() {
    let t = TempDir::new("deliberate-held");
    let both = || [Tier::Validation, Tier::Promotion].map(|x| held(t.path(), x));
    assert_eq!(both(), [false, false]);
    // a pause stops handouts, not the lane: no deliberate stop of the lane
    crate::pool_hold::pause(t.path(), "the filesystem cutover", "2026-11-28T19:00:00Z").unwrap();
    assert_eq!(both(), [false, false]);
    lane_hold::write(t.path(), &standing("2026-11-28T19:00:00Z", None, 0).hold).unwrap();
    assert_eq!(both(), [true, true]);
    let said = line(&standing("x", Some(60.0), 1), Path::new("/c"));
    assert!(said.starts_with("a deliberate stop: the lane is HELD (by the coordinator: the GM's wind-down), 1 hand-in(s) waiting under it - no runner starts until: make -C /c lane-release"), "{said}");
}

// The hold of 2026-12-22T19:24:04Z, placed for validation while its batch was in flight: promotion went on, so it is not held, and the
// batch's own end does not free validation. A tier is freed by its own work alone, begun after the hold was placed.
// Asserts COORDINATOR_KEPT_AWAKE.deliberate_stop.
#[test]
fn a_hold_holds_the_tier_that_has_not_begun_work_since() {
    let t = TempDir::new("deliberate-tiers");
    let common = t.path();
    let both = || [Tier::Validation, Tier::Promotion].map(|x| held(common, x));
    let log = karo_text::names::lane_dir(common).join(karo_text::names::LANE_LOG);
    let hold = |utc: &str| lane_hold::write(common, &standing(utc, None, 0).hold).unwrap();
    hold("2026-12-22T19:24:04Z");
    let line = |at: &str, event: &str, tier: &str| {
        format!("{{\"utc\":\"2026-12-22T{at}Z\",\"event\":\"{event}\",\"tier\":\"{tier}\"}}\n")
    };
    let mut text = line("19:00:00", "batch", "") + &line("19:24:04", "snapshot", "check");
    let mut now = |more: &str| {
        text.push_str(more);
        std::fs::write(&log, &text).unwrap();
        both()
    };
    let ends = line("19:30:00", "landed", "") + &line("19:30:00", "run", "check");
    assert_eq!(now(&ends), [true, true]);
    assert_eq!(now(&line("19:31:00", "snapshot", "check")), [true, false]);
    assert_eq!(now(&line("19:32:00", "batch", "")), [false, false]);
    // a later hold, under which neither has begun
    hold("2026-12-22T20:00:00Z");
    assert_eq!(both(), [true, true]);
    // a file that does not parse gives no time, and holds both; a live runner of promotion's is not held
    std::fs::write(lane_hold::path(common), "x").unwrap();
    assert_eq!(both(), [true, true]);
    for lock in [super::CHECK_LOCK, super::SUPERVISE_CHECK_LOCK] {
        let file = karo_text::names::lane_dir(common).join(lock);
        let live = karo_os::tool::flock_within(&file, 0.0).unwrap();
        assert_eq!(both(), [true, false], "{lock}");
        drop(live);
    }
}

// Asserts COORDINATOR_KEPT_AWAKE.deliberate_stop.
// Asserts LANE_HOLD_RELEASED.stale_bound.
// Asserts LANE_HOLD_RELEASED.standing_bound.
#[test]
fn a_hold_is_due_its_reminder_past_the_bound_or_stale_over_waiting_hand_ins() {
    let young = standing("x", Some(60.0), 0);
    assert!(!due(&young, REMIND_S, Some(1800.0)));
    assert!(due(&standing("x", Some(REMIND_S), 0), REMIND_S, None));
    // a time that does not parse is past any bound
    assert!(due(&standing("x", None, 0), REMIND_S, None));
    // hand-ins waiting past the stale-hold bound, unless a pause silences that rule
    let stale = standing("x", Some(1800.0), 2);
    assert!(due(&stale, REMIND_S, Some(1800.0)));
    assert!(!due(&stale, REMIND_S, None));
}

// Asserts COORDINATOR_KEPT_AWAKE.deliberate_stop.
// Asserts LANE_HOLD_RELEASED.reminded_once.
#[test]
fn the_reminder_is_said_once_a_hold_and_again_for_a_new_hold() {
    let t = TempDir::new("deliberate-remind");
    let clone = Path::new("/c");
    let first = standing("2026-11-28T19:00:00Z", Some(REMIND_S), 1);
    assert_eq!(remind_once(t.path(), clone, &first, || false), None);
    let said = remind_once(t.path(), clone, &first, || true).unwrap();
    assert!(said.contains("make -C /c lane-release"), "{said}");
    assert!(said.contains("Said once"), "{said}");
    assert!(reminded_path(t.path()).is_file());
    assert_eq!(remind_once(t.path(), clone, &first, || true), None);
    // a hold already reminded of is not asked whether it is due
    let asked = std::cell::Cell::new(false);
    let due = || asked.replace(true);
    assert_eq!(remind_once(t.path(), clone, &first, due), None);
    assert!(!asked.get());
    // a new hold is a new stop
    let next = standing("2026-11-28T20:00:00Z", Some(REMIND_S), 0);
    assert!(remind_once(t.path(), clone, &next, || true).is_some());
}

// Asserts COORDINATOR_KEPT_AWAKE.deliberate_stop.
// Asserts LANE_HOLD_RELEASED.standing_bound.
#[test]
fn the_bound_is_its_knob_or_the_default() {
    assert!((bound(&|_| None) - REMIND_S).abs() < f64::EPSILON);
    assert!((bound(&|k| (k == REMIND_KNOB).then(|| "60".to_owned())) - 60.0).abs() < f64::EPSILON);
    assert!((bound(&|_| Some("x".to_owned())) - REMIND_S).abs() < f64::EPSILON);
}

// The GM's own hold is said at one passing Stop a day, a new one at once; a hold of anyone else's at each.
// Asserts COORDINATOR_KEPT_AWAKE.deliberate_stop.
#[test]
fn a_hold_of_the_gm_s_is_said_once_a_day() {
    let t = TempDir::new("deliberate-said");
    let clone = Path::new("/c");
    let first = standing("2026-11-28T19:00:00Z", Some(60.0), 1);
    lane_hold::write(t.path(), &first.hold).unwrap();
    let due = |s: &Standing, now: f64| line_due(t.path(), clone, s, now);
    let said = |s: &Standing, now: f64| {
        due(s, now).is_some_and(|(_, record)| {
            record.iter().for_each(super::said);
            true
        })
    };
    // a saying another guard's refusal dropped is not recorded, so the line is still due
    assert!(due(&first, 990.0).is_some() && due(&first, 991.0).is_some());
    assert!(said(&first, 1000.0));
    assert!(!said(&first, 1000.0 + SAID_AGAIN_S - 1.0));
    assert!(said(&first, 1000.0 + SAID_AGAIN_S));
    assert!(said(
        &standing("2026-11-29T19:00:00Z", Some(60.0), 1),
        2000.0 + SAID_AGAIN_S
    ));
    let mut other = first;
    other.hold.reason = "the hand landing of T101, a GMT time".to_owned();
    assert!(!gms(t.path(), &other));
    assert!(said(&other, 5.0) && said(&other, 6.0));
}
