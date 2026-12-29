// Each step is given back on its own reading. All readings are seldom calm at once, so a step that a busy container or the process
// slots took would otherwise wait on every other reading as well.

use serde_json::json;

use super::super::{
    decide, decide_owed, owed_of, Adjuster, Owed, Reason, Seen, MEM_UP_S, PIDS_UP_S, QUIET_S,
};
use karo_lane::builder_auto;

// Another container, busy.
fn other() -> Vec<(String, f64, f64)> {
    vec![("442119b53894".to_owned(), 11.0, 2.4)]
}

// A sample every reading calls calm.
fn still(at: u64) -> Seen {
    Seen {
        at,
        busy: Vec::new(),
        held: 2,
        pids: Some((100, 2048)),
        mem: None,
    }
}

fn hist(end: u64, secs: u64, f: impl Fn(u64) -> Seen) -> Vec<Seen> {
    (0..=secs / 10).map(|i| f(end - secs + i * 10)).collect()
}

// A record written before the host's io and the slot waits left the rule still owes them steps; nothing holds those down any more.
// Would catch a count left under the ceiling for good by a reason that no reading clears.
// Asserts MEASURED_MAX_BUILDERS.stepped_by_sampler.
#[test]
fn a_step_an_older_record_owes_the_host_s_io_or_the_slot_waits_comes_back_once_all_is_calm() {
    let at0: u64 = 1_796_217_321;
    let why = "build-slot waits over 3 min a tree-hour for 10 min (4.5 now)";
    for owed in [json!({"slot": 1, "host": 2}), json!(null)] {
        let dir = karo_os::tempdir::TempDir::new("adjust-reasons");
        let common = dir.join("git");
        std::fs::create_dir_all(&common).unwrap();
        std::fs::write(
            builder_auto::path(&common),
            json!({"count": 3, "ceiling": 6, "at": at0, "from": 4, "why": why, "owed": owed})
                .to_string(),
        )
        .unwrap();
        let mut a = Adjuster::new();
        let end = at0 + 3600;
        let mut said = None;
        for at in (end - MEM_UP_S..=end).step_by(10) {
            let mut row = json!({"host": {"io_full": [0.0, 0.0, 9.0]}, "others": []});
            said = a.after(&common, &mut row, at, 6, 10).or(said);
        }
        let said = said.unwrap();
        assert!(said.contains("builders 3 -> 6 (ceiling 6): no other container busy"));
        let rec = builder_auto::record(&common).unwrap();
        assert_eq!(rec["owed"], json!({"mem": 0, "pids": 0, "busy": 0}));
    }
}

// Asserts MEASURED_MAX_BUILDERS.stepped_by_sampler.
#[test]
fn each_reason_s_step_comes_back_on_its_own_reading_and_none_while_a_down_reading_holds() {
    // another container busy a little while ago: the process slots' reading is calm, the container's own is not
    let was_busy = hist(10_000, PIDS_UP_S, |at| Seen {
        busy: if at == 10_000 - QUIET_S / 2 {
            other()
        } else {
            Vec::new()
        },
        ..still(at)
    });
    // the process slots short a little while ago: the other way about
    let was_short = hist(10_000, PIDS_UP_S, |at| Seen {
        pids: Some((if at == 10_000 - 100 { 1500 } else { 100 }, 2048)),
        ..still(at)
    });
    let pids = "a process-slot step given back: process slots under 0.7 of pids.max for 10 min (100 of 2048 now), no step-down reading held (1 owed)";
    let busy = "a busy-container step given back: no other container busy for 5 min, no step-down reading held (1 owed)";
    for (h, own, said, not_yet) in [
        (&was_busy, Reason::Pids, pids, Reason::Busy),
        (&was_short, Reason::Busy, busy, Reason::Pids),
    ] {
        // the all-calm up does not hold: nothing owed, nothing given back
        assert_eq!(decide(h, 2, 4, None, 10), None);
        let up = decide_owed(h, 2, 4, None, 10, Owed::of(own, 1)).unwrap();
        assert_eq!(
            (up.to, up.why.as_str(), up.owed),
            (4, said, Owed::default())
        );
        assert_eq!(decide_owed(h, 2, 4, None, 10, Owed::of(not_yet, 2)), None);
    }
    // a down reading now holds any step back
    let mut now = was_short.clone();
    now.last_mut().unwrap().busy = other();
    assert_eq!(
        decide_owed(&now, 2, 4, None, 10, Owed::of(Reason::Mem, 1)),
        None
    );
    // two owed, both readings calm: both given back, each named
    let up = decide_owed(&was_short, 2, 4, None, 10, Owed([1, 0, 1])).unwrap();
    assert_eq!((up.to, up.owed), (4, Owed::default()));
    assert!(up.why.contains("a memory step given back: "), "{}", up.why);
    assert!(up.why.contains("; a busy-container step given back: "));
}

// Asserts MEASURED_MAX_BUILDERS.stepped_by_sampler.
#[test]
fn a_step_down_is_owed_to_the_first_of_its_reasons() {
    let short = Some((1500, 2048));
    // memory is first in Reason::ALL, but at the whole limit no memory reading steps the count: the process slots'
    for (busy, pids, reason) in [
        (other(), short, Reason::Pids),
        (Vec::new(), short, Reason::Pids),
        (other(), Some((100, 2048)), Reason::Busy),
    ] {
        let h = hist(10_000, 30, |at| Seen {
            busy: busy.clone(),
            pids,
            ..still(at)
        });
        let down = decide(&h, 4, 4, None, 10).unwrap();
        assert_eq!(down.owed, Owed::of(reason, 1));
    }
}

// Asserts MEASURED_MAX_BUILDERS.stepped_by_sampler.
#[test]
fn the_all_calm_up_gives_back_every_reason_owed() {
    let calm = hist(10_000, MEM_UP_S, still);
    let up = decide_owed(&calm, 2, 4, None, 10, Owed([0, 1, 1])).unwrap();
    assert!(up.why.starts_with("no other container busy"), "{}", up.why);
    assert_eq!((up.to, up.owed), (4, Owed::default()));
    // nothing owed: the up gives back nothing
    assert_eq!(decide(&calm, 2, 4, None, 10).unwrap().owed, Owed::default());
}

// Asserts MEASURED_MAX_BUILDERS.stepped_by_sampler.
#[test]
fn the_owed_steps_are_kept_to_the_room_under_the_ceiling_a_busy_container_s_given_up_first() {
    let o = Owed([1, 1, 2]);
    assert_eq!(o.total(), 4);
    assert_eq!(o.capped(2), Owed([1, 1, 0]));
    assert_eq!(o.capped(1), Owed([1, 0, 0]));
    assert_eq!(o.capped(0), Owed::default());
    assert_eq!(o.capped(9), o);
    assert_eq!(o.json(), json!({"mem": 1, "pids": 1, "busy": 2}));
    assert_eq!(Reason::ALL.map(Reason::key), ["mem", "pids", "busy"]);
}

// Asserts MEASURED_MAX_BUILDERS.stepped_by_sampler.
#[test]
fn a_record_s_owed_is_read_from_its_owed_its_mem_owed_or_its_why() {
    let of = |v: serde_json::Value| owed_of(&v);
    assert_eq!(
        of(json!({"owed": {"pids": 2, "busy": 1}, "mem_owed": 5})),
        Owed([0, 2, 1])
    );
    assert_eq!(
        of(json!({"mem_owed": 1, "from": 4, "count": 3, "why": "another container (x) busy"})),
        Owed::of(Reason::Mem, 1)
    );
    for (why, r) in [
        ("another container (d0f463e1a723) busy: io full avg60 16.5% (over 3), 0.40 cores (over 2)", Reason::Busy),
        ("the container's process slots: 1500 of 2048 tasks in use (pids.current), over 0.7 of pids.max (1433)", Reason::Pids),
        ("the handout's memory reading past its line for 3 min", Reason::Mem),
        // two named: memory's first
        ("another container (x) busy; the containers' shared memory cap: 9.80 of 10.00 GiB", Reason::Mem),
    ] {
        assert_eq!(of(json!({"from": 4, "count": 3, "why": why})), Owed::of(r, 1), "{why}");
    }
    // an up, or a why naming no reading that decides: nothing owed
    for (from, why) in [
        (2, "another container (x) busy"),
        (4, "set by hand"),
        (4, "host io full avg300 over 5% for 10 min (6.0% now)"),
    ] {
        assert_eq!(
            of(json!({"from": from, "count": 3, "why": why})),
            Owed::default()
        );
    }
    assert_eq!(of(json!({})), Owed::default());
}
