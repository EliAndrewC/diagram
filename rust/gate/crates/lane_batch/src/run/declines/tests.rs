// The step's declining state on the lane's log: its one line, its one `owed` line past the bound, and its clearing.

use super::super::bare::{bare, lane_at};
use super::{after, since, status_line, OWED, OWED_S};

const MOVED: &str = "the runner's build is behind the tree's tool";

// The runner's build behind the tree's tool is the state said (`form/step.rs`), once, and owed once past its bound.
// Asserts COORDINATOR_KEPT_AWAKE.decline_said.
#[test]
fn a_decline_is_said_once_owed_once_past_its_bound_and_cleared() {
    let b = bare("lane-declines");
    let at = |t: f64, why: Option<&str>| after(&lane_at(&b.common, &|| t), why).unwrap();
    at(1000.0, Some(MOVED));
    assert!(status_line(&b.lines()).contains(MOVED));
    assert_eq!(since(&b.lines(), MOVED), Some(1000.0));
    assert_eq!(since(&b.lines(), "another"), None);
    at(999.0 + OWED_S, Some(MOVED));
    assert_eq!(b.events(), ["declines"]);
    at(1000.0 + OWED_S, Some(MOVED));
    at(2000.0 + OWED_S, Some(MOVED));
    assert_eq!(b.events(), ["declines", "owed"]);
    let owed = b.lines().pop().unwrap();
    assert_eq!(owed["why"], OWED);
    let line = owed["line"].as_str().unwrap();
    let minutes = (OWED_S / 60.0).round();
    let head = format!("lane: no batch formed for {minutes} minutes with hand-ins waiting (since ");
    assert!(line.starts_with(&head), "{line}");
    let declines = format!("the runner declines: {MOVED}");
    assert!(line.ends_with(&declines), "{line}");
    assert!(owed.get("info").is_none());
    at(1000.0, None);
    at(1000.0, None);
    assert_eq!(b.events(), ["declines", "owed", "declines"]);
    assert_eq!(b.lines()[2]["cleared"], true);
    assert_eq!(status_line(&b.lines()), "");
}

// Catches a clearing read past: a state met again counts from its first line since the clearing.
// Asserts COORDINATOR_KEPT_AWAKE.decline_said.
#[test]
fn a_state_met_again_after_a_clearing_counts_from_its_first_line_since() {
    let b = bare("lane-declines-again");
    let at = |t: f64, why: Option<&str>| after(&lane_at(&b.common, &|| t), why).unwrap();
    at(1000.0, Some(MOVED));
    at(1100.0, None);
    assert_eq!(since(&b.lines(), MOVED), None);
    at(1200.0, Some(MOVED));
    assert_eq!(since(&b.lines(), MOVED), Some(1200.0));
}
