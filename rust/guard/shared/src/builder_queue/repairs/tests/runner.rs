//! A REPAIR THE LANE'S RUNNER OWNS (468 T141; main r198 and fix-ups r187, r188, 2026-12-03): at `lane-dispatch` `runner` an entry
//! whose last `owed` line naming it is moved - its builder started, or due at its gate's end - is the runner's, passed over; once
//! the runner gives it up (a line naming it written unmoved: its builder ended with nothing handed in) it is the session's again.

use super::super::*;
use super::{put, world};

const OWED_MOVED: &str = r#"{"utc": "2026-11-28T03:00:10Z", "event": "owed", "batch": "461-7", "repair": "r1", "line": "lane: owed r1", "moved": true, "deferred": true}"#;
const OWED_WOKE: &str = r#"{"utc": "2026-11-28T03:00:20Z", "event": "owed", "batch": "461-7", "repair": "r1", "line": "lane: r1's builder ended with nothing handed in"}"#;

fn runner(common: &std::path::Path, state: &str) {
    let clone = common.parent().unwrap();
    put(
        &clone.join(crate::switches::FILE),
        &format!(r#"{{"lane-dispatch": {{"state": "{state}"}}}}"#),
    );
}

fn lane_with(common: &std::path::Path, extra: &[&str]) {
    let mut text = super::LANE.to_owned();
    for l in extra {
        text.push_str(l);
        text.push('\n');
    }
    put(&common.join("l7r-lane/lane.jsonl"), &text);
}

fn ready(common: &std::path::Path) -> Vec<String> {
    offer(common, &[]).ready.into_iter().map(|r| r.id).collect()
}

#[test]
fn a_repair_whose_builder_the_runner_starts_is_never_offered_until_it_gives_it_up() {
    let (_dir, common) = world("runner-owned");
    runner(&common, "runner");
    lane_with(&common, &[OWED_MOVED]);
    let o = offer(&common, &[]);
    assert!(!o.ready.iter().any(|r| r.id == "r1"));
    let (_, why) = o.passed.iter().find(|(r, _)| r.id == "r1").unwrap();
    assert_eq!(
        why,
        "the lane's runner owns it (lane-dispatch=runner): its builder started or due - it wakes the session if that builder hands in nothing"
    );
    // its builder ended with nothing handed in: the runner's line written unmoved - the session's again
    lane_with(&common, &[OWED_MOVED, OWED_WOKE]);
    assert_eq!(ready(&common), ["r1", "r2", "r3"]);
}

#[test]
fn at_the_session_s_dispatch_or_with_no_moved_line_the_repair_is_offered() {
    let (_dir, common) = world("runner-session");
    runner(&common, "session");
    lane_with(&common, &[OWED_MOVED]);
    assert_eq!(ready(&common), ["r1", "r2", "r3"]);
    // the runner's knob, but no owed line naming the repair moved
    runner(&common, "runner");
    lane_with(&common, &[]);
    assert_eq!(ready(&common), ["r1", "r2", "r3"]);
}

/// 468 T153 (r213, 2026-12-04): a taking of main's conflict, filed outside the correctness tier's runner, is that runner's from the
/// filing while it lives - its next step owes and starts it - and the session's where no such runner lives; its owed line, once
/// written, rules as any other.
#[test]
fn a_taking_of_main_s_conflict_is_the_tier_runner_s_before_its_owed_line_while_it_lives() {
    let (_dir, common) = world("runner-take-main");
    runner(&common, "runner");
    let entries = std::fs::read_to_string(common.join("l7r-lane/repairs.jsonl")).unwrap();
    put(
        &common.join("l7r-lane/repairs.jsonl"),
        &format!(
            "{entries}{}\n",
            r#"{"utc": "2026-12-04T13:06:29Z", "repair": "r213", "feature": "", "tasks": [], "kind": "integrate", "ejected": [], "batch": "main-0eb5", "why": "main", "units": ["a.rs (a line)"], "attempt": "git merge"}"#
        ),
    );
    let took = r#"{"utc": "2026-12-04T13:06:29Z", "event": "take-main", "main": "0eb5", "conflict": ["a.rs (a line)"], "repair": "r213"}"#;
    lane_with(&common, &[took]);
    // no tier runner lives: no step will come, so the session's
    assert_eq!(ready(&common), ["r1", "r2", "r3", "r213"]);
    assert!(runner_owned(&common).is_empty());
    let lock =
        std::fs::File::create(common.join("l7r-lane").join(crate::lane_wake::CHECK_LOCK)).unwrap();
    assert!(crate::tool::flock(&lock, "-x"));
    let o = offer(&common, &[]);
    let (_, why) = o.passed.iter().find(|(r, _)| r.id == "r213").unwrap();
    assert_eq!(
        why,
        "the correctness tier's runner owns it (lane-dispatch=runner): it starts its builder at its next step, where its taking of main meets this conflict again - it wakes the session if that builder hands in nothing"
    );
    assert_eq!(runner_owned(&common), ["r213"]);
    // a taking's conflict line that names no repair (none filed yet) gives the runner nothing
    let unfiled = r#"{"utc": "2026-12-04T13:06:00Z", "event": "take-main", "main": "0eb4", "conflict": ["b.rs (a line)"], "repair": ""}"#;
    lane_with(&common, &[unfiled, took]);
    assert_eq!(runner_owned(&common), ["r213"]);
    // its builder started: moved, the runner's as T141 reads it
    let moved = r#"{"utc": "2026-12-04T13:12:05Z", "event": "owed", "id": "take-main-0eb5", "repair": "r213", "line": "lane: r213", "moved": true}"#;
    lane_with(&common, &[took, moved]);
    let o = offer(&common, &[]);
    let (_, why) = o.passed.iter().find(|(r, _)| r.id == "r213").unwrap();
    assert_eq!(why, RUNNER_OWNS);
    // the runner gave it up (its brief refused, or its builder ended with nothing): the session's, though the tier runner lives
    let woke = r#"{"utc": "2026-12-04T13:20:00Z", "event": "owed", "id": "take-main-0eb5", "repair": "r213", "line": "lane: r213 not started"}"#;
    lane_with(&common, &[took, moved, woke]);
    assert_eq!(ready(&common), ["r1", "r2", "r3", "r213"]);
    // at the session's dispatch, none is the runner's
    runner(&common, "session");
    lane_with(&common, &[took]);
    assert!(runner_owned(&common).is_empty());
    drop(lock);
}
