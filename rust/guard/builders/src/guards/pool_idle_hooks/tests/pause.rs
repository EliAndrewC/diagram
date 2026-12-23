// The pool's pause and the Stop (468 T140, 477 T400), moved out of `tests.rs` at the 1,000-line bar by 485 T143.

use serde_json::{json, Value};

use super::{put, stop, world};
use crate::guards::pool_idle_hooks::GUARD;
use l7r_hooks::protocol::{run, Event};

// 468 T140: under the pool's pause (`make pool-pause`) the coordinator's Stop over a free tree and a READY entry says nothing (an open
// batch still holds it, 477 T400); a subagent's stop reads no pause; the resume names no pick either (477 T633: the pool rule's
// demand retired).
// GUARD_EDIT_OK: feature 477 T400 - the pause test's doc names the open batch case
// Asserts COORDINATOR_KEPT_AWAKE.pause_holds_wake.
// Asserts POOL_TREES_KEPT_BUSY.pause_silences.
#[test]
fn the_pools_pause_silences_the_stop() {
    l7r_base::log::quiet();
    let (_dir, clone) = world("pause", "T3 fix crates=rust/guard files=-\n");
    l7r_base::env::set("POOL_IDLE_ROOT", &clone);
    let ask = |input: Value| {
        let mut event = Event {
            name: "Stop".to_owned(),
            input,
        };
        run(&mut event, &[GUARD]).stdout
    };
    let common = clone.join(".git");
    l7r_lane::pool_hold::pause(&common, "the GM stopped the run", "t").unwrap();
    assert_eq!(ask(stop("done")), "");
    let mut sub = stop("done");
    sub["agent_id"] = json!("a1");
    assert_eq!(ask(sub), "");
    // GUARD_EDIT_OK: feature 477 T400 - an open batch still holds the paused Stop, naming the wait and no handout
    let batch = json!({"event": "batch", "batch": "461-1", "changes": ["abcdef1"]});
    put(&common.join("l7r-lane/lane.jsonl"), &format!("{batch}\n"));
    let lane = ask(stop("done"));
    let waits = lane.contains("watchdog") && !lane.contains("builder-brief");
    assert!(waits, "{lane}");
    // GUARD_EDIT_OK: feature 477 T633 - the resume holds no Stop over the pick: the pool rule's demand is retired
    l7r_lane::pool_hold::resume(&common).unwrap();
    let resumed = ask(stop("done"));
    assert!(!resumed.contains("make builder-brief"), "{resumed}");
    l7r_base::env::unset("POOL_IDLE_ROOT");
}

// GUARD_EDIT_OK: feature 499 T23 - the soft cap's pause ends the turn quietly over an open batch, the lane rule back once it lifts
// 499 T23 (the GM 2026-12-20): under `make pool-pause SOFT_CAP=1` the coordinator's Stop over an open batch asks no watchdog and no
// LANE_WAIT_OK - on 2026-12-20 from 16:48Z it did at each stop - and once the pause lifts the lane rule holds it as before; the GM's
// own pause leaves the lane rule standing (the test above).
// Asserts COORDINATOR_KEPT_AWAKE.pause_holds_wake.
// Asserts POOL_TREES_KEPT_BUSY.pause_silences.
#[test]
fn a_soft_cap_pause_ends_the_turn_quietly() {
    l7r_base::log::quiet();
    let (dir, clone) = world("soft-cap-quiet", "T3 fix crates=rust/guard files=-\n");
    l7r_base::env::set("POOL_IDLE_ROOT", &clone);
    let caps = dir.join("usage-cap");
    std::fs::create_dir_all(&caps).unwrap();
    // the cap in force at the figure the pause was made at, so it stands
    let at = json!({"acct": {"cap": 60}}).to_string();
    std::fs::write(caps.join("caps.json"), at).unwrap();
    l7r_base::env::set("USAGE_CAP_DIR", &caps);
    let ask = |input: Value| {
        let mut event = Event {
            name: "Stop".to_owned(),
            input,
        };
        run(&mut event, &[GUARD]).stdout
    };
    let common = clone.join(".git");
    let batch = json!({"event": "batch", "batch": "461-1", "changes": ["abcdef1"]});
    put(&common.join("l7r-lane/lane.jsonl"), &format!("{batch}\n"));
    let z = l7r_lane::pool_hold::Pause {
        reason: "the weekly soft cap (60%) is reached".to_owned(),
        utc: "2026-12-20T16:48:00Z".to_owned(),
        soft_cap: Some(l7r_base::soft_cap::SoftCap {
            account: "acct".to_owned(),
            usage: 61.0,
            cap: 60.0,
        }),
    };
    l7r_lane::pool_hold::pause_as(&common, &z).unwrap();
    assert_eq!(ask(stop("done")), "");
    assert_eq!(ask(stop("done")), "");
    l7r_lane::pool_hold::resume(&common).unwrap();
    let lane = ask(stop("done"));
    assert!(lane.contains("watchdog"), "{lane}");
    l7r_base::env::unset("USAGE_CAP_DIR");
    l7r_base::env::unset("POOL_IDLE_ROOT");
}
