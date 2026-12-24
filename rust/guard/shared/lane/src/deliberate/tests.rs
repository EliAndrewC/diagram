// A deliberate stop: a recorded lane hold is read, said in one line, and reminded of once past its bound.

use super::{
    bound, due, gms, held, line, line_due, remind_once, reminded_path, REMIND_KNOB, REMIND_S,
    SAID_AGAIN_S,
};
use crate::lane_hold::{self, Hold, Standing};
use l7r_base::tempdir::TempDir;
use std::path::Path;

fn standing(utc: &str, age_s: Option<f64>, waiting: usize) -> Standing {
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
        waiting,
    }
}

// Asserts COORDINATOR_KEPT_AWAKE.deliberate_stop.
#[test]
fn a_recorded_hold_is_a_deliberate_stop_and_a_pause_is_not() {
    let t = TempDir::new("deliberate-held");
    assert!(!held(t.path()));
    // a pause stops handouts, not the lane: no deliberate stop of the lane
    crate::pool_hold::pause(t.path(), "the filesystem cutover", "2026-11-28T19:00:00Z").unwrap();
    assert!(!held(t.path()));
    lane_hold::write(t.path(), &standing("2026-11-28T19:00:00Z", None, 0).hold).unwrap();
    assert!(held(t.path()));
    let said = line(&standing("x", Some(60.0), 1), Path::new("/c"));
    assert!(said.starts_with("a deliberate stop: the lane is HELD (by the coordinator: the GM's wind-down), 1 hand-in(s) waiting under it - no runner starts until: make -C /c lane-release"), "{said}");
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
    assert_eq!(remind_once(t.path(), clone, &first, false), None);
    let said = remind_once(t.path(), clone, &first, true).unwrap();
    assert!(said.contains("make -C /c lane-release"), "{said}");
    assert!(said.contains("Said once"), "{said}");
    assert!(reminded_path(t.path()).is_file());
    assert_eq!(remind_once(t.path(), clone, &first, true), None);
    // a new hold is a new stop
    let next = standing("2026-11-28T20:00:00Z", Some(REMIND_S), 0);
    assert!(remind_once(t.path(), clone, &next, true).is_some());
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
    let said = |s: &Standing, now: f64| line_due(t.path(), clone, s, now).is_some();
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
