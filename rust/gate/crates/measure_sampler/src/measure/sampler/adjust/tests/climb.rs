// The step up goes the whole way: once what stepped the count down has cleared, the count returns to the ceiling in one step, less
// the steps whose reason still stands. One builder a gap took five gaps to go from 3 to 8 after a lifted memory cap.

use serde_json::json;

use super::super::{
    decide, decide_owed, decide_rule, Adjuster, Deciding, Last, Owed, Reason, Seen, HOST_UP_S,
    MEM_UP_S, STEP_GAP_S,
};
use super::{busy, calm, hist};
use l7r_lane::builder_auto;

const GIB: u64 = 1 << 30;
const NOW: u64 = 10_000;

// A calm history with the memory limit lowered to 8 GiB until `lifted`, whole since.
fn capped_until(lifted: u64) -> Vec<Seen> {
    hist(NOW, HOST_UP_S, |at| Seen {
        mem: Some((4 * GIB, if at < lifted { 8 } else { 10 } * GIB)),
        ..calm(at)
    })
}

fn climbing(climb: usize) -> Deciding {
    Deciding {
        climb,
        ..Deciding::ALL
    }
}

// Asserts MEASURED_MAX_BUILDERS.stepped_by_sampler.
#[test]
fn a_lifted_cap_takes_the_count_to_the_ceiling_in_one_step_once_its_window_has_passed() {
    // two steps owed, the rest of the room a ceiling raised meanwhile
    let owed = Owed::of(Reason::Mem, 2);
    let whole = capped_until(NOW - MEM_UP_S);
    let up = decide_owed(&whole, 3, 8, Some(NOW - STEP_GAP_S), 10, owed).unwrap();
    assert_eq!((up.to, up.owed), (8, Owed::default()));
    // whole for less than the window, or the gap still running: not yet
    let lately = capped_until(NOW - MEM_UP_S + 10);
    assert_eq!(decide_owed(&lately, 3, 8, None, 10, owed), None);
    let soon = Some(NOW - STEP_GAP_S + 10);
    assert_eq!(decide_owed(&whole, 3, 8, soon, 10, owed), None);
}

// Asserts MEASURED_MAX_BUILDERS.stepped_by_sampler.
#[test]
fn a_step_whose_reason_still_stands_is_kept_and_the_rest_given_back() {
    // a busy container five minutes ago: its own two steps stand, the process slots' three are given back
    let h = hist(NOW, HOST_UP_S, |at| {
        if at == NOW - 300 {
            busy(at)
        } else {
            calm(at)
        }
    });
    let up = decide_owed(&h, 3, 8, None, 10, Owed([0, 3, 0, 2, 0])).unwrap();
    assert_eq!((up.to, up.owed), (6, Owed::of(Reason::Busy, 2)));
    assert!(
        up.why.starts_with("a process-slot step given back: ")
            && !up.why.contains("busy-container")
            && up.why.ends_with("(5 owed)"),
        "{}",
        up.why
    );
    // only the standing reason owed: a ceiling raised over it waits for it to clear
    let stands = Owed::of(Reason::Busy, 2);
    assert_eq!(decide_owed(&h, 3, 8, None, 10, stands), None);
}

// Asserts MEASURED_MAX_BUILDERS.stepped_by_sampler.
#[test]
fn a_ceiling_raised_over_a_lowered_limit_is_reached_but_for_the_one_step_that_stands() {
    let h = capped_until(NOW + 10);
    // the one step owed stands, and the room the raised ceiling made is taken
    let first = Owed::of(Reason::Mem, 1);
    let up = decide_owed(&h, 3, 8, None, 10, first).unwrap();
    assert_eq!((up.to, up.owed), (7, first));
    assert_eq!(up.why, "room under the recorded count: memory in use within the lowered limit's margin for 10 min, no step-down reading held (1 owed)");
    // at the floor the lowered limit took no step: one is owed from here, so the climb is not undone at the next sample
    let up = decide(&h, 2, 4, None, 10).unwrap();
    assert_eq!((up.to, up.owed), (3, first));
}

// Asserts MEASURED_MAX_BUILDERS.stepped_by_sampler.
#[test]
fn the_knob_bounds_one_step_up() {
    let h = hist(NOW, HOST_UP_S, calm);
    let owed = Owed([0, 2, 0, 0, 2]);
    let step = |climb, count, owed| {
        let s = decide_rule(&h, count, 8, None, 10, owed, climbing(climb)).unwrap();
        (s.to, s.owed)
    };
    assert_eq!(step(1, 4, owed), (5, Owed([0, 1, 0, 0, 2])));
    // three across two reasons, then no more than the room
    assert_eq!(step(3, 4, owed), (7, Owed::of(Reason::Slot, 1)));
    assert_eq!(step(3, 7, Owed::of(Reason::Slot, 1)), (8, Owed::default()));
    assert_eq!(step(0, 4, owed), (8, Owed::default()));
}

// Asserts MEASURED_MAX_BUILDERS.stepped_by_sampler.
#[test]
fn a_step_down_waits_for_no_gap_after_a_step_up_and_for_one_after_a_step_down() {
    let h = hist(
        NOW,
        HOST_UP_S,
        |at| if at == NOW { busy(at) } else { calm(at) },
    );
    let after = |up| {
        let last = Some(Last { at: NOW - 10, up });
        decide_rule(&h, 8, 8, last, 10, Owed::default(), Deciding::ALL).map(|s| s.to)
    };
    assert_eq!((after(true), after(false)), (Some(7), None));
    // a step up waits for the gap after either
    let quiet = hist(NOW, HOST_UP_S, calm);
    for up in [true, false] {
        let last = Some(Last { at: NOW - 10, up });
        let step = decide_rule(&quiet, 3, 8, last, 10, Owed::default(), Deciding::ALL);
        assert_eq!(step, None);
    }
}

// The sampler itself: the record's step read as up or down, and the knob read from the clone's record.
// Asserts MEASURED_MAX_BUILDERS.stepped_by_sampler.
#[test]
fn the_sampler_climbs_by_the_recorded_knob_and_steps_down_at_the_next_sample() {
    let dir = l7r_base::tempdir::TempDir::new("adjust-climb");
    let common = dir.join("git");
    std::fs::create_dir_all(&common).unwrap();
    let home = l7r_lane_facts::knobs::clone_of(&common);
    std::fs::create_dir_all(home.join("docs/settings")).unwrap();
    let knob = json!({"step-up-builders": {"state": "4", "why": "w", "who": "E", "utc": "2026-12-23T13:00:00Z"}});
    std::fs::write(home.join(l7r_lane_facts::switches::FILE), knob.to_string()).unwrap();
    let at0: u64 = 1_797_600_000;
    std::fs::write(
        builder_auto::path(&common),
        json!({"count": 3, "ceiling": 8, "at": at0 - STEP_GAP_S, "from": 4, "why": "w", "owed": {"pids": 5}}).to_string(),
    )
    .unwrap();
    let row = |cores: f64| json!({"host": {"io_full": [0.0, 0.0, 0.5]}, "others": [{"id": "d0f463e1a723", "io_full": [0.0, 0.0, 0.0], "cpu_cores": cores}]});
    let mut a = Adjuster::new();
    a.hist = hist(at0 - 10, HOST_UP_S, calm);
    let count = || builder_auto::record(&common).unwrap()["count"].as_u64();
    a.after(&common, &mut row(0.1), at0, 8, 10).unwrap();
    assert_eq!(count(), Some(7));
    a.after(&common, &mut row(4.0), at0 + 10, 8, 10).unwrap();
    assert_eq!(count(), Some(6));
    assert_eq!(a.after(&common, &mut row(4.0), at0 + 20, 8, 10), None);
}
