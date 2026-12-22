// GUARD_EDIT_OK: feature 468 T107 - the lane hold's prompt test, moved from tests.rs to keep it under the file-scale bar
// THE LANE HOLD AT THE PROMPT (461 T152, 468 T107): its own file beside `layout.rs`, so `tests.rs` stays under the file-scale bar.

use serde_json::json;

use super::World;
use l7r_hooks::protocol::Answer;

// GUARD_EDIT_OK: feature 461 T152 - adding an operation: RED FIRST, a standing hold on the lane named at the prompt
// GUARD_EDIT_OK: feature 468 T107 - RED FIRST: the hold named once until it changes (was at every prompt)
// RED FIRST (461 T152, 468 T107): while `make lane-hold` stands over the clone's lane, the coordinator's next prompt names it in one
// line - its age, holder and reason, the hand-ins waiting under it and the release command - after the lane's unread lines -
// and later prompts say nothing of it until another hold stands or it is released and placed
// again; a subagent's prompt, and a lane with no hold, say nothing of it.
// Asserts LANE_HOLD_RELEASED.named_at_prompt.
#[test]
fn a_standing_hold_on_the_lane_is_named_once_until_it_changes() {
    let w = World::new("lane-hold");
    let lane = w.common.join("l7r-lane");
    std::fs::create_dir_all(&lane).unwrap();
    // a hold placed after this clock reads zero minutes old, whenever the test runs
    std::fs::write(
        lane.join("hold.json"),
        "{\"utc\": \"2999-01-01T00:00:00Z\", \"reason\": \"the hand landing of T101\", \"who\": \"the tree c\"}\n",
    )
    .unwrap();
    let want = format!("lane: the lane is HELD (0 min, by the tree c: the hand landing of T101), 0 hand-in(s) waiting under it - no runner starts until: make -C {} lane-release", w.clone.display());
    assert_eq!(w.prompt("s", ""), want);
    // 468 T107 (the GM 2026-12-03, "make each say a thing once until it changes"): said once a hold, the lane's own lines still said
    std::fs::write(
        lane.join("lane.jsonl"),
        "{\"event\": \"owed\", \"batch\": \"461-1\", \"line\": \"lane: batch 461-1 landed\"}\n",
    )
    .unwrap();
    assert_eq!(w.prompt("s", ""), "lane: batch 461-1 landed");
    assert!(w.prompt("s", "").is_empty());
    // another hold (placed at another time) is new: said again
    std::fs::write(
        lane.join("hold.json"),
        "{\"utc\": \"2999-01-01T00:00:01Z\", \"reason\": \"the hand landing of T101\", \"who\": \"the tree c\"}\n",
    )
    .unwrap();
    assert_eq!(w.prompt("s", ""), want);
    assert!(w.prompt("s", "").is_empty());
    // a session's start that keeps its context leaves the record; a compaction forgets it, so the hold is said again (451 T170)
    let starts = |start: serde_json::Value| w.run("SessionStart", start).is_empty();
    assert!(starts(json!({"session_id": "s", "source": "startup"})));
    assert!(w.prompt("s", "").is_empty());
    assert!(starts(json!({"session_id": "s", "source": "compact"})));
    assert_eq!(w.prompt("s", ""), want);
    // a start with no session id has nothing to forget
    assert!(starts(json!({"source": "compact"})));
    assert!(w.prompt("s", "").is_empty());
    // a subagent's prompt is not the session's
    let sub = w.run(
        "UserPromptSubmit",
        json!({"session_id": "s", "agent_id": "a1"}),
    );
    assert!(sub.is_empty());
    std::fs::remove_file(lane.join("hold.json")).unwrap();
    assert!(w.prompt("s", "").is_empty());
    // released and placed again as it was: said again
    std::fs::write(
        lane.join("hold.json"),
        "{\"utc\": \"2999-01-01T00:00:01Z\", \"reason\": \"the hand landing of T101\", \"who\": \"the tree c\"}\n",
    )
    .unwrap();
    assert_eq!(w.prompt("s", ""), want);
}

// GUARD_EDIT_OK: 495 T74 - fixing a guard that fires on another session: the hold is the coordinator's session's alone
// 495 T74 (process-drift in 495 T68's close-out): in the develop branch layout the hold is said to the coordinator's session alone -
// the session standing in the coordinator's tree - never to another top-level session of the checkout (one in the main checkout, or
// a briefed builder in a pool tree, even one whose claim names the coordinator's tree), which is told neither the hold nor its
// release command, nor any unnamed-session notice; the coordinator's session, standing anywhere under its tree, is still told it.
// Asserts LANE_HOLD_RELEASED.named_at_prompt.
#[test]
fn the_hold_is_said_to_the_coordinators_session_alone() {
    let w = World::new("lane-hold-alone");
    let lane = w.common.join("l7r-lane");
    std::fs::create_dir_all(&lane).unwrap();
    std::fs::write(
        lane.join("hold.json"),
        "{\"utc\": \"2999-01-01T00:00:00Z\", \"reason\": \"the cutover\", \"who\": \"the tree c\"}\n",
    )
    .unwrap();
    let pool = w.main.join(".worktrees/b1");
    std::fs::create_dir_all(&pool).unwrap();
    w.claim("b", &w.clone);
    for (sid, cwd) in [("m", &w.main), ("b", &pool)] {
        let at = |source: &str| json!({"session_id": sid, "cwd": cwd.to_string_lossy(), "source": source});
        assert!(w.run("UserPromptSubmit", at("")).is_empty(), "{sid}");
        assert!(w.run("SessionStart", at("compact")).is_empty(), "{sid}");
        assert!(w.run("UserPromptSubmit", at("")).is_empty(), "{sid}");
    }
    let sub = w.clone.join("scripts");
    std::fs::create_dir_all(&sub).unwrap();
    let mine = json!({"session_id": "s", "cwd": sub.to_string_lossy()});
    let said = w.run("UserPromptSubmit", mine);
    assert!(
        matches!(&said[..], [Answer::Print(l)] if l.starts_with("lane: the lane is HELD")),
        "{said:?}"
    );
}
