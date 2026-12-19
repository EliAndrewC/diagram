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
