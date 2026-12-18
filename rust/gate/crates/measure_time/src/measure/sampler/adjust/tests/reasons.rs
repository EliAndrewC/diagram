// EACH STEP IS GIVEN BACK ON ITS OWN READING (470 T62): on 2026-12-02 the sampler stepped 4 to 3 at 03:44:43Z and again at
// 13:15:21Z on build-slot waits, and the all-calm up that alone gave such a step back held in 201 of 4,571 samples (the slot
// reading under its line for ten minutes in 354, the host's io under 3% for twenty in 3,051): a step a busy container, the
// host's io, the build-slot waits or the process slots took waited on every other reading as well.

use serde_json::json;

use super::super::{
    decide, decide_owed, owed_of, Adjuster, Owed, Reason, Seen, HOST_DOWN_S, HOST_UP_S,
    SLOT_DOWN_S, SLOT_LINE,
};
use l7r_shared::builder_auto;

// A row with the host's io between its lines (neither down nor up), another container quiet, memory roomy and the build-slot
// waits under their line: only the slot waits' own reading is calm.
fn row(slot: f64) -> serde_json::Value {
    json!({"host": {"io_full": [0.0, 0.0, 4.0]}, "others": [], "shared": {"max": 10_737_418_240_u64, "used": 2_791_728_742_u64},
        "slot_wait": {"per_tree_hour": slot}})
}

#[test]
fn a_step_on_build_slot_waits_comes_back_once_they_have_stayed_under_their_line_whatever_the_host_reads(
) {
    let dir = l7r_shared::tempdir::TempDir::new("adjust-reasons");
    let common = dir.join("git");
    std::fs::create_dir_all(&common).unwrap();
    // the record of 2026-12-02 13:15:21Z (before 470 T62: no owed reasons): its why names the slot waits, so one step is owed
    let at0: u64 = 1_796_217_321;
    std::fs::write(
        builder_auto::path(&common),
        json!({"count": 3, "ceiling": 4, "at": at0, "from": 4, "why": "build-slot waits over 3 min a tree-hour for 10 min (4.5 now)"}).to_string(),
    )
    .unwrap();
    let mut a = Adjuster::new();
    let mut said = None;
    let end = at0 + 3600;
    for at in (end - HOST_UP_S..=end).step_by(10) {
        let mut r = row(SLOT_LINE - 2.0);
        said = a.after(&common, &mut r, at, 4, 10).or(said);
    }
    // RED FIRST (the old rule): the host's io never under 3% here, so the all-calm up never holds and nothing is said
    let said = said.unwrap();
    assert!(
        said.contains("builders 3 -> 4 (ceiling 4): a build-slot step given back (470 T62)"),
        "{said}"
    );
    let rec = builder_auto::record(&common).unwrap();
    assert_eq!(rec["count"].as_u64(), Some(4));
    assert_eq!(rec["owed"]["slot"].as_u64(), Some(0));
}

// A sample every reading calls calm but the host's io, between its lines (neither down nor up).
fn between(at: u64) -> Seen {
    Seen {
        at,
        host300: Some(4.0),
        busy: Vec::new(),
        held: 2,
        slot: Some(0.5),
        pids: Some((100, 2048)),
        mem: None,
    }
}

fn hist(end: u64, secs: u64, f: impl Fn(u64) -> Seen) -> Vec<Seen> {
    (0..=secs / 10).map(|i| f(end - secs + i * 10)).collect()
}

#[test]
fn each_reason_s_step_comes_back_on_its_own_reading_and_none_while_a_down_reading_holds() {
    let h = hist(10_000, HOST_UP_S, between);
    // the all-calm up does not hold (the host's io at 4%): nothing owed, nothing given back
    assert_eq!(decide(&h, 2, 4, None, 10), None);
    for (r, said) in [
        (Reason::Slot, "a build-slot step given back (470 T62): build-slot waits under 6 min a tree-hour for 10 min (0.5 now), no step-down reading held (1 owed)"),
        (Reason::Busy, "a busy-container step given back (470 T62): no other container busy for 10 min, no step-down reading held (1 owed)"),
        (Reason::Pids, "a process-slot step given back (470 T62): process slots under 0.5 of pids.max for 10 min (100 of 2048 now), no step-down reading held (1 owed)"),
    ] {
        let up = decide_owed(&h, 2, 4, None, 10, Owed::of(r, 1)).unwrap();
        assert_eq!((up.to, up.why.as_str(), up.owed), (3, said, Owed::default()));
    }
    // the host's own step waits on the host's own reading
    assert_eq!(
        decide_owed(&h, 2, 4, None, 10, Owed::of(Reason::Host, 1)),
        None
    );
    let cool = hist(10_000, HOST_UP_S, |at| Seen {
        host300: Some(1.0),
        // over the line but for one sample in ten: neither its down nor its up holds
        slot: Some(if at % 100 == 0 { 0.0 } else { SLOT_LINE + 1.0 }),
        ..between(at)
    });
    let up = decide_owed(&cool, 2, 4, None, 10, Owed::of(Reason::Host, 2)).unwrap();
    assert_eq!(
        (up.why.as_str(), up.owed),
        ("a host-io step given back (470 T62): host io full avg300 under 3% for 20 min (1.0% now), no step-down reading held (2 owed)", Owed::of(Reason::Host, 1))
    );
    // a slot step owed while the slot waits are over their line inside the window: none
    assert_eq!(
        decide_owed(&cool, 2, 4, None, 10, Owed::of(Reason::Slot, 1)),
        None
    );
    // a down reading now holds any step back (the slot waits over their line for their window)
    let hot = hist(10_000, HOST_UP_S, |at| Seen {
        slot: Some(SLOT_LINE + 1.0),
        ..between(at)
    });
    assert_eq!(
        decide_owed(&hot, 2, 4, None, 10, Owed::of(Reason::Pids, 1)),
        None
    );
    // two owed: the first of Reason::ALL whose reading is calm is given back
    let two = Owed([0, 0, 0, 1, 1]);
    let up = decide_owed(&h, 2, 4, None, 10, two).unwrap();
    assert_eq!(up.owed, Owed::of(Reason::Slot, 1));
}

#[test]
fn a_step_down_is_owed_to_the_first_of_its_reasons() {
    // memory first in Reason::ALL, but no memory reading steps the count since 477 T631: the busy container's
    let both = hist(10_000, 30, |at| Seen {
        busy: vec![("442119b53894".to_owned(), 11.0, 0.1)],
        pids: Some((1100, 2048)),
        ..between(at)
    });
    assert_eq!(
        decide(&both, 4, 4, None, 10).unwrap().owed,
        Owed::of(Reason::Pids, 1)
    );
    let pids = hist(10_000, 30, |at| Seen {
        pids: Some((1100, 2048)),
        ..between(at)
    });
    assert_eq!(
        decide(&pids, 4, 4, None, 10).unwrap().owed,
        Owed::of(Reason::Pids, 1)
    );
    let slot = hist(10_000, SLOT_DOWN_S, |at| Seen {
        slot: Some(SLOT_LINE + 1.0),
        ..between(at)
    });
    assert_eq!(
        decide(&slot, 4, 4, None, 10).unwrap().owed,
        Owed::of(Reason::Slot, 1)
    );
    let host = hist(10_000, HOST_DOWN_S, |at| Seen {
        host300: Some(6.0),
        ..between(at)
    });
    assert_eq!(
        decide(&host, 4, 4, None, 10).unwrap().owed,
        Owed::of(Reason::Host, 1)
    );
}

#[test]
fn the_all_calm_up_gives_back_the_first_reason_owed() {
    let calm = hist(10_000, HOST_UP_S, |at| Seen {
        host300: Some(1.0),
        ..between(at)
    });
    let owed = Owed([0, 0, 1, 0, 1]);
    let up = decide_owed(&calm, 2, 4, None, 10, owed).unwrap();
    assert!(up.why.starts_with("no other container busy"), "{}", up.why);
    assert_eq!(up.owed, Owed::of(Reason::Slot, 1));
    // nothing owed: the up gives back nothing
    assert_eq!(decide(&calm, 2, 4, None, 10).unwrap().owed, Owed::default());
}

#[test]
fn the_owed_steps_are_kept_to_the_room_under_the_ceiling_slot_waits_given_up_first() {
    let o = Owed([1, 0, 1, 0, 2]);
    assert_eq!(o.total(), 4);
    assert_eq!(o.capped(2), Owed([1, 0, 1, 0, 0]));
    assert_eq!(o.capped(1), Owed([1, 0, 0, 0, 0]));
    assert_eq!(o.capped(0), Owed::default());
    assert_eq!(o.capped(9), o);
    assert_eq!(
        o.json(),
        json!({"mem": 1, "pids": 0, "host": 1, "busy": 0, "slot": 2})
    );
    assert_eq!(
        Reason::ALL.map(Reason::key),
        ["mem", "pids", "host", "busy", "slot"]
    );
}

#[test]
fn a_record_s_owed_is_read_from_its_owed_its_mem_owed_or_its_why() {
    let of = |v: serde_json::Value| owed_of(&v);
    assert_eq!(
        of(json!({"owed": {"slot": 2, "busy": 1}, "mem_owed": 5})),
        Owed([0, 0, 0, 1, 2])
    );
    assert_eq!(
        of(json!({"mem_owed": 1, "from": 4, "count": 3, "why": "build-slot waits over"})),
        Owed::of(Reason::Mem, 1)
    );
    for (why, r) in [
        ("another container (d0f463e1a723) busy: io full avg60 16.5% (over 3), 0.40 cores (over 2)", Reason::Busy),
        ("host io full avg300 over 5% for 10 min (6.0% now)", Reason::Host),
        ("the container's process slots: 1100 of 2048 tasks in use (pids.current), over 0.5 of pids.max (1024)", Reason::Pids),
        ("the handout's memory reading past its line for 3 min", Reason::Mem),
        // two named: memory's first
        ("another container (x) busy; the containers' shared memory cap: 9.80 of 10.00 GiB", Reason::Mem),
    ] {
        assert_eq!(of(json!({"from": 4, "count": 3, "why": why})), Owed::of(r, 1), "{why}");
    }
    // an up, or a why naming no reading: nothing owed
    assert_eq!(
        of(json!({"from": 2, "count": 3, "why": "build-slot waits over"})),
        Owed::default()
    );
    assert_eq!(
        of(json!({"from": 4, "count": 3, "why": "set by hand"})),
        Owed::default()
    );
    assert_eq!(of(json!({})), Owed::default());
}

// THE FLOOR'S OWN READING IS UNDER THE LINE (470 T65): on 2026-12-02 00:00-13:38Z the slot reading with 2 pool trees held had a
// median of 3.9 min a tree-hour (615 samples) and with 3 a median of 5.2 (1,360), so a line of 3.0 held the count at the floor of
// two on waits a step cannot remove. At those readings no slot step is taken, and a slot step owed is given back.
#[test]
fn the_floor_s_own_slot_reading_takes_no_step_and_gives_a_slot_step_back() {
    for floor in [3.9, 5.2] {
        let calm = hist(10_000, HOST_UP_S, |at| Seen {
            host300: Some(1.0),
            slot: Some(floor),
            ..between(at)
        });
        // RED FIRST (the line at 3.0): the slot down held, and no up (0 passed, 1 failed on the old line)
        assert_eq!(decide(&calm, 4, 4, None, 10).map(|s| s.to), None, "{floor}");
        let back = decide_owed(&calm, 2, 4, None, 10, Owed::of(Reason::Slot, 1)).unwrap();
        assert_eq!(back.to, 3, "{floor}");
    }
}
