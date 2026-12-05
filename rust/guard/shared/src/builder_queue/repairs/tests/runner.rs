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
