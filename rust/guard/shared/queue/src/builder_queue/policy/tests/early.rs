// 499 T73: a task whose run-list builder stopped before building, too early, is passed over by the ranking - what `make builder-next`
// and the runner's walk read - said with the report's reason and what lifts it, until then; the last move of a task stands, and a
// lane repair is never held so. WHY: the runner briefed 499 T63 three times in 7 minutes on 2026-12-21, each builder finding it
// too early.

use super::*;
use std::fmt::Write as _;

// GUARD_EDIT_OK: feature 499 T73 - a task its builder found too early passed over till its reason can have changed
// Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
// Asserts BUILDER_SCHEDULING_POLICY.one_ranking.
#[test]
fn a_task_its_builder_found_too_early_is_passed_over_till_its_time() {
    let (_dir, clone) = world("early", "");
    answered(&clone);
    let before = names(&ranked(&clone, "").work);
    assert!(before.contains(&"462 T533".to_owned()), "{before:?}");
    let log = clone.join(".git/l7r-lane/lane.jsonl");
    let mut text = std::fs::read_to_string(&log).unwrap();
    let mv = |utc: &str, until: &str| {
        format!("{{\"utc\": \"{utc}\", \"event\": \"move\", \"move\": \"{}\", \"task\": \"462 T533\", \"why\": \"too early\", \"until\": \"{until}\"}}\n", crate::builder_queue::policy::early::EARLY)
    };
    // an older move lifted long ago, the last one standing till 2999
    text.push_str(&mv("2026-12-20T00:00:00Z", "2026-12-20T01:00:00Z"));
    text.push_str(&mv("2026-12-21T00:00:00Z", "2999-01-01T00:00:00Z"));
    std::fs::write(&log, &text).unwrap();
    let r = ranked(&clone, "");
    assert!(!names(&r.work).contains(&"462 T533".to_owned()));
    let why = r
        .passed
        .iter()
        .find(|p| p.name == "462 T533")
        .map(|p| p.why.clone());
    assert_eq!(
        why.as_deref(),
        Some("its run-list builder stopped before building (too early): held off not before 2999-01-01T00:00:00Z")
    );
    let common = clone.join(".git");
    let held = crate::builder_queue::policy::early::standing(&common, &clone, l7r_base::iso::now());
    assert_eq!(held.len(), 1);
    // its time come: offered again
    text.push_str(&mv("2026-12-21T01:00:00Z", "2026-12-21T02:00:00Z"));
    std::fs::write(&log, &text).unwrap();
    assert!(names(&ranked(&clone, "").work).contains(&"462 T533".to_owned()));
    let held = crate::builder_queue::policy::early::standing(&common, &clone, l7r_base::iso::now());
    assert!(held.is_empty());
}

// A repair of a held task is still offered: the lane's own entry.
// Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
// Asserts BUILDER_SCHEDULING_POLICY.one_ranking.
#[test]
fn a_repair_of_a_task_held_off_is_still_offered() {
    let (_dir, clone) = world("early-repair", "");
    let log = clone.join(".git/l7r-lane/lane.jsonl");
    let mut text = std::fs::read_to_string(&log).unwrap();
    let _ = writeln!(text, "{{\"utc\": \"2026-12-21T00:00:00Z\", \"event\": \"move\", \"move\": \"{}\", \"task\": \"462 T301\", \"after\": \"462 T9999\"}}", crate::builder_queue::policy::early::EARLY);
    std::fs::write(&log, &text).unwrap();
    let r = ranked(&clone, "");
    assert!(r
        .work
        .iter()
        .any(|w| matches!(w.work.source, Source::Repair(_))));
    assert!(r
        .passed
        .iter()
        .any(|p| p.name == "462 T301" && p.why.contains("until 462 T9999 lands")));
}

// 499 T62: a task waiting on a lane repair is held off while that repair is open, and offered once it is not.
// Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
// Asserts BUILDER_SCHEDULING_POLICY.one_ranking.
#[test]
fn a_task_waiting_on_a_repair_is_held_off_while_the_repair_is_open() {
    let (_dir, clone) = world("early-r", "");
    let log = clone.join(".git/l7r-lane/lane.jsonl");
    let mut text = std::fs::read_to_string(&log).unwrap();
    let _ = writeln!(text, "{{\"utc\": \"2026-12-21T00:00:00Z\", \"event\": \"move\", \"move\": \"{}\", \"task\": \"462 T533\", \"why\": \"waits\", \"after\": \"r1\"}}", crate::builder_queue::policy::early::EARLY);
    std::fs::write(&log, &text).unwrap();
    // the world's r1 stands open
    let r = ranked(&clone, "");
    let why = r
        .passed
        .iter()
        .find(|p| p.name == "462 T533")
        .map(|p| p.why.clone());
    assert_eq!(
        why.as_deref(),
        Some("its run-list builder stopped before building (waits): held off until r1 lands")
    );
    // r1 answered: no repair open, the task offered
    answered(&clone);
    assert!(names(&ranked(&clone, "").work).contains(&"462 T533".to_owned()));
}
