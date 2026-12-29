// The pool's pause and the Stop.

use serde_json::{json, Value};

use super::{put, stop, world};
use crate::guards::pool_idle_hooks::GUARD;
use karo_hooks::protocol::{run, Event};

// Under the pool's pause (`make pool-pause`) the coordinator's Stop over a free tree and a READY entry says nothing, though an
// open batch still holds it; a subagent's stop reads no pause; and the resume names no task either.
// Asserts COORDINATOR_KEPT_AWAKE.pause_holds_wake.
// Asserts POOL_TREES_KEPT_BUSY.pause_silences.
#[test]
fn the_pools_pause_silences_the_stop() {
    karo_os::log::quiet();
    let (_dir, clone) = world("pause", super::OPEN_SPEC);
    karo_text::env::set("POOL_IDLE_ROOT", &clone);
    let ask = |input: Value| {
        let mut event = Event {
            name: "Stop".to_owned(),
            input,
        };
        run(&mut event, &[GUARD]).stdout
    };
    let common = clone.join(".git");
    karo_lane::pool_hold::pause(&common, "the GM stopped the run", "t").unwrap();
    assert_eq!(ask(stop("done")), "");
    let mut sub = stop("done");
    sub["agent_id"] = json!("a1");
    assert_eq!(ask(sub), "");
    // An open batch still holds the paused Stop, naming the watchdog and no handout.
    let batch = json!({"event": "batch", "batch": "461-1", "changes": ["abcdef1"]});
    put(&common.join("karo-lane/lane.jsonl"), &format!("{batch}\n"));
    let lane = ask(stop("done"));
    let waits = lane.contains("watchdog") && !lane.contains("builder-brief");
    assert!(waits, "{lane}");
    // The resume holds no Stop over the READY entry.
    karo_lane::pool_hold::resume(&common).unwrap();
    let resumed = ask(stop("done"));
    assert!(!resumed.contains("make builder-brief"), "{resumed}");
    karo_text::env::unset("POOL_IDLE_ROOT");
}

// Under `make pool-pause SOFT_CAP=1` the coordinator's Stop over an open batch asks for no watchdog and no `LANE_WAIT_OK`, since
// the session is winding down and would be asked at every stop. Once the pause lifts, the lane rule holds it again. The GM's own
// pause leaves the lane rule standing (the test above).
// Asserts COORDINATOR_KEPT_AWAKE.pause_holds_wake.
// Asserts POOL_TREES_KEPT_BUSY.pause_silences.
#[test]
fn a_soft_cap_pause_ends_the_turn_quietly() {
    karo_os::log::quiet();
    let (dir, clone) = world("soft-cap-quiet", super::OPEN_SPEC);
    karo_text::env::set("POOL_IDLE_ROOT", &clone);
    let caps = dir.join("usage-cap");
    std::fs::create_dir_all(&caps).unwrap();
    // The cap in force is not above the usage the pause was made at, so the pause stands.
    let at = json!({"acct": {"cap": 60}}).to_string();
    std::fs::write(caps.join("caps.json"), at).unwrap();
    karo_text::env::set("USAGE_CAP_DIR", &caps);
    let ask = |input: Value| {
        let mut event = Event {
            name: "Stop".to_owned(),
            input,
        };
        run(&mut event, &[GUARD]).stdout
    };
    let common = clone.join(".git");
    let batch = json!({"event": "batch", "batch": "461-1", "changes": ["abcdef1"]});
    put(&common.join("karo-lane/lane.jsonl"), &format!("{batch}\n"));
    let z = karo_lane::pool_hold::Pause {
        reason: "the weekly soft cap (60%) is reached".to_owned(),
        utc: "2026-12-20T16:48:00Z".to_owned(),
        soft_cap: Some(karo_base::soft_cap::SoftCap {
            account: "acct".to_owned(),
            usage: 61.0,
            cap: 60.0,
            resets: None,
        }),
    };
    karo_lane::pool_hold::pause_as(&common, &z).unwrap();
    assert_eq!(ask(stop("done")), "");
    assert_eq!(ask(stop("done")), "");
    karo_lane::pool_hold::resume(&common).unwrap();
    let lane = ask(stop("done"));
    assert!(lane.contains("watchdog"), "{lane}");
    karo_text::env::unset("USAGE_CAP_DIR");
    karo_text::env::unset("POOL_IDLE_ROOT");
}
