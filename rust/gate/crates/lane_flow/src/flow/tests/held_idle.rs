// A pool tree held for its task with its run-list builder ended (the runner's `run-ended`) and no brief since is held idle: at a full
// builder count it is no place of the count's, so the pool-idle Stop and the lane's offer walk on to the next pick. Its task briefed again,
// it counts once more. Counted throughout, it would hold a builder's place with no builder in it.

use serde_json::json;

use super::World;
use karo_text::builder_pool;

// One JSON line appended to `path`, its directory made.
fn append(path: &std::path::Path, line: &serde_json::Value) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    let was = std::fs::read_to_string(path).unwrap_or_default();
    std::fs::write(path, format!("{was}{line}\n")).unwrap();
}

#[test]
fn a_tree_held_idle_beside_a_full_count_is_passed_over_until_its_task_is_briefed_again() {
    let w = World::new("flow-held-idle");
    let mut trees = builder_pool::read_all(&w.common);
    for t in &mut trees {
        if t.tree == w.tree {
            t.since = "2026-12-17T11:12:23Z".to_owned();
        }
    }
    builder_pool::write(&w.common, &trees).unwrap();
    let count = || {
        let read = karo_lane::lane_wake::Reading::new(w.common.clone());
        karo_queue::builder_queue::held_at(&read, &builder_pool::read(&w.common), 1)
    };
    // T01's builder at work: the count of 1 is full
    assert_eq!(count(), Some(1));
    let tree = w.tree.to_string_lossy();
    let lane = karo_text::names::lane_dir(&w.common).join(karo_text::names::LANE_LOG);
    append(
        &lane,
        &json!({"utc": "2026-12-17T11:15:32Z", "event": "move", "move": "run-dispatch", "task": "900 T01", "agent_log": "/l/run.log", "builder": tree}),
    );
    append(
        &lane,
        &json!({"utc": "2026-12-17T12:25:04Z", "event": "move", "move": "run-ended", "task": "900 T01", "agent_log": "/l/run.log", "owes": true}),
    );
    // its builder ended, its work kept in the tree: held idle, the count not reached
    assert_eq!(count(), None);
    assert!(w.tree.is_dir());
    // T01 briefed again: counted once more
    let pool = w.common.join(karo_text::names::POOL_LOG);
    append(
        &pool,
        &json!({"utc": "2026-12-17T12:40:00Z", "event": "brief", "tree": tree, "detail": "900 T01", "kind": "fix"}),
    );
    assert_eq!(count(), Some(1));
}

// The same for a builder the session dispatched, whose end the builder-stop guard writes to the pool's log: its tree may stay held with
// finished work whose tick waits on another task.
#[test]
fn a_tree_a_hand_dispatched_builder_left_held_is_passed_over_as_the_runner_s_is() {
    let w = World::new("flow-held-idle-hand");
    let since = "2026-12-21T12:24:05Z";
    let mut trees = builder_pool::read_all(&w.common);
    for t in trees.iter_mut().filter(|t| t.tree == w.tree) {
        t.since = since.to_owned();
    }
    builder_pool::write(&w.common, &trees).unwrap();
    let pool = w.common.join(karo_text::names::POOL_LOG);
    let tree = w.tree.to_string_lossy();
    append(
        &pool,
        &json!({"utc": since, "event": "brief", "tree": tree, "detail": "900 T01", "kind": "fix", "hand": true}),
    );
    let count = || {
        let read = karo_lane::lane_wake::Reading::new(w.common.clone());
        karo_queue::builder_queue::held_at(&read, &builder_pool::read(&w.common), 1)
    };
    assert_eq!(count(), Some(1));
    let own = w.common.join("agent-a1.jsonl");
    let brief = format!("BUILDER-BRIEF 900 T01 KIND=fix JOBS=1 TREE={tree}");
    append(
        &own,
        &json!({"timestamp": "2026-12-21T12:25:00Z", "message": {"content": brief}}),
    );
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap();
    karo_queue::handout::idle::hand::record(&w.common, &own, now.as_secs());
    assert_eq!(count(), None);
    assert!(w.tree.is_dir());
}
