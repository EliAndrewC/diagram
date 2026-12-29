// What each runner would lose to `make lane-stop NOW=1`, over logs of the forms the runners write.

use crate::asks::tests::repo;
use karo_gate_core::ci::fixtures::put;
use serde_json::{json, Value};

use super::{promotion, validation};

// What `read` says of `lines`, the lane's log of a new clone, at a fixed time.
fn said(name: &str, lines: &[Value], read: fn(&std::path::Path, f64) -> String) -> String {
    let dir = repo(name);
    let text: String = lines.iter().map(|l| l.to_string() + "\n").collect();
    put(dir.path(), ".git/karo-lane/lane.jsonl", &text);
    let now = karo_os::iso::epoch("2026-12-20T11:00:59Z");
    read(&dir.path().join(".git"), now)
}

fn line(utc: &str, event: &str, mut more: Value) -> Value {
    more["utc"] = json!(format!("2026-12-20T{utc}Z"));
    more["event"] = json!(event);
    more
}

fn batch() -> Value {
    line(
        "10:00:00",
        "batch",
        json!({"batch": "lane-1", "changes": ["a"]}),
    )
}

#[test]
fn a_batch_loses_its_attempt_in_flight_counted_from_the_line_that_began_it() {
    let own = |utc: &str, event: &str, mut more: Value| {
        more["batch"] = json!("lane-1");
        line(utc, event, more)
    };
    let tier_start = line("10:58:00", "start", json!({"tier": "check", "pid": 2}));
    let cases = [
        (vec![batch(), tier_start], 60),
        // the runner's own restart gates the batch again
        (
            vec![batch(), line("10:40:00", "start", json!({"pid": 1}))],
            20,
        ),
        // a flaky suite run again begins an attempt; one only noted, and an owed line, do not
        (
            vec![
                batch(),
                own("10:50:00", "flaky", json!({"again": true})),
                own("10:52:00", "flaky", json!({})),
                own("10:55:00", "owed", json!({})),
            ],
            10,
        ),
        (
            vec![batch(), own("10:45:00", "stop", json!({"open": true}))],
            15,
        ),
    ];
    for (lines, want) in cases {
        assert_eq!(
            said("in-flight-batch", &lines, validation),
            format!("batch lane-1 (gate), its attempt {want} min in: run again from its start at the next make lane-start")
        );
    }
}

#[test]
fn a_batch_with_no_gate_under_way_or_none_open_loses_nothing() {
    let none = "no batch open, nothing to lose";
    assert_eq!(said("in-flight-none", &[], validation), none);
    let landed = line("10:20:00", "landed", json!({"batch": "lane-1"}));
    assert_eq!(
        said("in-flight-landed", &[batch(), landed], validation),
        none
    );
    let fixing = [
        batch(),
        line("10:20:00", "run", json!({"batch": "lane-1", "code": 2})),
        line(
            "10:21:00",
            "fixup",
            json!({"batch": "lane-1", "repair": "r1"}),
        ),
    ];
    assert_eq!(
        said("in-flight-fixing", &fixing, validation),
        "batch lane-1 (fix-up), no attempt in flight"
    );
}

#[test]
fn a_batch_parked_by_the_validation_switch_loses_nothing() {
    let dir = repo("in-flight-parked");
    put(
        dir.path(),
        ".git/karo-lane/lane.jsonl",
        &format!("{}\n", batch()),
    );
    let by = karo_lane::tiers::By {
        why: "a test of it",
        who: "test",
        utc: "2026-12-20T10:00:00Z",
    };
    let common = dir.path().join(".git");
    let home = karo_lane_facts::knobs::clone_of(&common);
    karo_lane::tiers::set(&home, karo_lane::tiers::VALIDATION, "off", by).unwrap();
    assert_eq!(
        validation(&common, 0.0),
        "batch lane-1 parked (validation is off), nothing to lose"
    );
}

#[test]
fn a_check_loses_the_whole_of_it_from_its_snapshot() {
    let cut = line(
        "10:38:00",
        "snapshot",
        json!({"tier": "check", "id": "check-9", "snapshot": "s", "changes": ["a"]}),
    );
    let of = |event: &str, code: i32| {
        line(
            "10:50:00",
            event,
            json!({"tier": "check", "id": "check-9", "code": code}),
        )
    };
    let none = "no check in flight, nothing to lose";
    let lost = |state: &str| {
        format!("check-9 ({state}), 22 min in: thrown away, a new check cut at the next make lane-start")
    };
    let read = |more: &[Value]| {
        let lines = [std::slice::from_ref(&cut), more].concat();
        said("in-flight-check", &lines, promotion)
    };
    assert_eq!(said("in-flight-no-check", &[], promotion), none);
    assert_eq!(read(&[]), lost("checking"));
    // its bisection is lost with it, so it counts from the snapshot still
    assert_eq!(read(&[of("run", 2)]), lost("finding bad commit"));
    assert_eq!(read(&[of("run", 0), of("moved", 0)]), none);
    // stuck: the runner waits for staging to move
    assert_eq!(read(&[of("run", 2), of("owed", 0)]), none);
}
