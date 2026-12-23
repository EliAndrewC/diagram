// A deliberate stop at the coordinator's Stop (477 T750): a recorded lane hold holds no Stop over the lane resting and prints its
// one line; a pool pause alone silences no stall, and a hold no owed dispatch.
// GUARD_EDIT_OK: feature 477 T750 - adding an operation, the deliberate stop's guard tests

use serde_json::json;

use super::{owed_world, put, stalled_world, stop};
use crate::guards::pool_idle_hooks::GUARD;
use l7r_hooks::protocol::{run, Event};
use l7r_lane::lane_hold::{self, Hold};

fn ask(message: &str) -> String {
    let mut event = Event {
        name: "Stop".to_owned(),
        input: stop(message),
    };
    run(&mut event, &[GUARD]).stdout
}

fn hold(utc: &str) -> Hold {
    Hold {
        utc: utc.to_owned(),
        reason: "the GM's wind-down".to_owned(),
        who: "the coordinator".to_owned(),
        wind_down: false,
    }
}

// The time now, as the lane's log writes one.
fn now() -> String {
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "epoch seconds, whole and after 1970"
    )]
    l7r_base::iso::utc(l7r_base::iso::now() as u64)
}

// RED FIRST (477 T750; 2026-12-17's wind-down): the lane HELD and the pool PAUSED over work kept from develop past the heartbeat's
// ceiling - `Lane::Stalled` held every Stop, asking for the watchdog and `LANE_WAIT_OK`. Now the Stop passes, printing the hold's
// one line. The pool's pause alone holds the stall as before (it stops handouts, not the lane); released, the stall holds again.
// Asserts COORDINATOR_KEPT_AWAKE.deliberate_stop.
// Asserts COORDINATOR_KEPT_AWAKE.pause_holds_wake.
#[test]
fn a_held_lane_holds_no_stop_over_a_stall_and_a_pause_alone_still_does() {
    l7r_base::log::quiet();
    let (_dir, clone, proc) = stalled_world("deliberate", Some("2026-11-30T12:26:00Z"));
    let common = clone.join(".git");
    l7r_base::env::set("POOL_IDLE_ROOT", &clone);
    l7r_base::env::set("POOL_IDLE_PROC", &proc);
    let at = now();
    lane_hold::write(&common, &hold(&at)).unwrap();
    l7r_lane::pool_hold::pause(&common, "the filesystem cutover", &at).unwrap();
    let out = ask("Wound down.");
    assert!(!out.contains("\"decision\":\"block\""), "{out}");
    assert!(
        out.contains("pool-idle: a deliberate stop: the lane is HELD ("),
        "{out}"
    );
    assert!(out.contains("the GM's wind-down"), "{out}");
    // an open batch under it holds nothing either
    let batch = json!({"event": "batch", "batch": "461-1", "changes": ["abcdef1"]});
    put(&common.join("l7r-lane/lane.jsonl"), &format!("{batch}\n"));
    assert!(!ask("done").contains("\"decision\":\"block\""));
    // the hold released, the pool still paused: the lane's work holds the Stop again
    lane_hold::remove(&common).unwrap();
    let paused = ask("done");
    assert!(paused.contains("\"decision\":\"block\""), "{paused}");
    assert!(paused.contains("watchdog"), "{paused}");
    l7r_lane::pool_hold::resume(&common).unwrap();
    l7r_base::env::unset("POOL_IDLE_PROC");
    l7r_base::env::unset("POOL_IDLE_ROOT");
}

// A hold stops landings, not a tier review: the owed dispatch still holds the Stop under it, the hold's reminder not yet due.
// Asserts COORDINATOR_KEPT_AWAKE.owed_dispatch_stop.
#[test]
fn a_held_lane_still_holds_the_stop_over_an_owed_dispatch() {
    l7r_base::log::quiet();
    let (_dir, clone, proc) = owed_world("deliberate-owed", "/c/.git/l7r-lane/reviews/464-1.md");
    lane_hold::write(&clone.join(".git"), &hold(&now())).unwrap();
    l7r_base::env::set("POOL_IDLE_ROOT", &clone);
    l7r_base::env::set("POOL_IDLE_PROC", &proc);
    let out = ask("done");
    assert!(out.contains("\"decision\":\"block\""), "{out}");
    assert!(out.contains("its tier review is owed"), "{out}");
    assert!(!out.contains("a deliberate stop"), "{out}");
    l7r_base::env::unset("POOL_IDLE_PROC");
    l7r_base::env::unset("POOL_IDLE_ROOT");
}

// A subagent's Stop reads no deliberate stop and prints nothing of it.
// Asserts COORDINATOR_KEPT_AWAKE.deliberate_stop.
#[test]
fn a_subagent_s_stop_says_nothing_of_a_deliberate_stop() {
    l7r_base::log::quiet();
    let (_dir, clone, proc) = stalled_world("deliberate-sub", None);
    lane_hold::write(&clone.join(".git"), &hold("2026-11-30T12:26:00Z")).unwrap();
    l7r_base::env::set("POOL_IDLE_ROOT", &clone);
    l7r_base::env::set("POOL_IDLE_PROC", &proc);
    let mut input = stop("done");
    input["agent_id"] = json!("a1");
    let mut event = Event {
        name: "Stop".to_owned(),
        input,
    };
    assert_eq!(run(&mut event, &[GUARD]).stdout, "");
    l7r_base::env::unset("POOL_IDLE_PROC");
    l7r_base::env::unset("POOL_IDLE_ROOT");
}

// RED FIRST (495 T75; found by process-drift in 495 T68's close-out, never seen in a run): the reminder was judged on the session's
// clone, which in the develop branch layout answers the coordinator's tree from every tree - so a Stop of a session standing in
// another tree (a review's, a builder's by hand) was held with it, and, the reminder recorded once a hold for the whole checkout,
// the coordinator was then never held. Now a session outside the tree the pool names the coordinator's is neither held nor uses it
// up; the coordinator's own Stop is held once.
// Asserts COORDINATOR_KEPT_AWAKE.coordinator_alone.
// Asserts LANE_HOLD_RELEASED.reminded_once.
#[test]
fn a_session_outside_the_coordinator_s_tree_is_not_reminded_and_leaves_the_reminder_to_it() {
    l7r_base::log::quiet();
    let (dir, clone) = super::hold_world("elsewhere", true);
    let proc = clone.join("proc");
    std::fs::create_dir_all(&proc).unwrap();
    let pool = |coordinator: &std::path::Path| {
        let trees = json!({"trees": [{"tree": coordinator, "feature": "", "tasks": ["coordinator"], "since": ""}]});
        put(&clone.join(".git/builder-pool.json"), &trees.to_string());
    };
    pool(&dir.join("coordinator"));
    l7r_base::env::set("POOL_IDLE_ROOT", &clone);
    l7r_base::env::set("POOL_IDLE_PROC", &proc);
    let other = ask("done");
    pool(&clone);
    let own = ask("done");
    let again = ask("done");
    l7r_base::env::unset("POOL_IDLE_PROC");
    l7r_base::env::unset("POOL_IDLE_ROOT");
    assert!(!other.contains("past its reminder bound"), "{other}");
    assert!(own.contains("past its reminder bound"), "{own}");
    assert!(own.contains("\"decision\":\"block\""), "{own}");
    assert!(!again.contains("past its reminder bound"), "{again}");
}
