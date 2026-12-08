//! THE BUILD-SLOT WAITS REPORTED, NOT DECIDING (470 T106): the GM set 5 builders at 12:45:22Z on 2026-12-04 for a trial judged on
//! task throughput alone ("slot waits and step-downs are reported, not deciding"; `docs/process/process-decisions.md`, "The 5-builder
//! trial"), and at 12:55:47Z the sampler stepped the count to 4 on "build-slot waits over 6 min a tree-hour for 10 min (26.0 now)".
//! With the tiers' knob `slot-wait-report-only` on, the slot reading steps nothing down and holds nothing up; memory, the process
//! slots and the host's io still step the count down.

use serde_json::json;

use super::super::{
    decide_rule, Adjuster, Deciding, Owed, Reason, Seen, HOST_DOWN_S, HOST_UP_S, SLOT_DOWN_S,
    SLOT_LINE,
};
use l7r_shared::builder_auto;

// The fixtures' 26.0 slot reading stands over the line, held at compile time (clippy's assertions_on_constants refuses it at run time).
const _: () = assert!(SLOT_LINE < 26.0);

/// A row with every reading calm, one pool tree held: its slot reading is the waits the adjuster holds.
fn row() -> serde_json::Value {
    json!({"held": ["b1"], "host": {"io_full": [0.0, 0.0, 1.0]}, "others": [],
        "shared": {"max": 10_737_418_240_u64, "used": 2_791_728_742_u64}})
}

/// The world: a common directory beside its clone's switch record, the knob set to `knob` (none: no entry).
fn world(name: &str, knob: Option<&str>) -> (l7r_shared::tempdir::TempDir, std::path::PathBuf) {
    let dir = l7r_shared::tempdir::TempDir::new(name);
    let common = dir.join("git");
    std::fs::create_dir_all(&common).unwrap();
    if let Some(state) = knob {
        let home = l7r_shared::tiers::clone_of(&common);
        std::fs::create_dir_all(home.join("docs/settings")).unwrap();
        std::fs::write(
            home.join(l7r_shared::switches::FILE),
            json!({"slot-wait-report-only": {"state": state, "why": "the trial", "who": "E", "utc": "2026-12-04T13:00:00Z"}}).to_string(),
        )
        .unwrap();
    }
    (dir, common)
}

/// The sampler run from a count of 5 (the ceiling) over `SLOT_DOWN_S` and a minute, one tree waiting on a slot throughout: what
/// it said.
fn run(common: &std::path::Path) -> Option<String> {
    let end: u64 = 1_796_391_347;
    let mut a = Adjuster::new();
    // one tree waiting the whole run: about 59 min a tree-hour, over the line
    #[expect(
        clippy::cast_precision_loss,
        reason = "epoch seconds are far under 2^52"
    )]
    a.slots
        .waits
        .push(((end - SLOT_DOWN_S - 600) as f64, (end + 60) as f64));
    let mut said = None;
    for at in (end - SLOT_DOWN_S - 60..=end).step_by(10) {
        let mut r = row();
        said = a.after(common, &mut r, at, 5, 10).or(said);
    }
    said
}

#[test]
fn with_the_knob_on_build_slot_waits_step_nothing_down() {
    // RED FIRST (the old rule): the slot waits held over their line for 10 min step 5 to 4, the knob unread
    let (_dir, common) = world("adjust-report-only-on", Some("on"));
    assert_eq!(run(&common), None);
    assert!(builder_auto::record(&common).is_none());
    // the rule before the knob, off or no entry: the slot waits still step it down
    for knob in [Some("off"), None] {
        let (_dir, common) = world("adjust-report-only-off", knob);
        let said = run(&common).unwrap();
        assert!(
            said.contains(
                "builders 5 -> 4 (ceiling 5): build-slot waits over 6 min a tree-hour for 10 min"
            ),
            "{said}"
        );
    }
}

/// A sample every reading calls calm but the build-slot waits, far over their line (2026-12-04 12:55:47Z's 26.0).
fn slow(at: u64) -> Seen {
    Seen {
        at,
        host300: Some(1.0),
        busy: Vec::new(),
        held: 5,
        slot: Some(26.0),
        mem: Some((2.6, 10.0)),
        pids: Some((100, 2048)),
        line: None,
    }
}

fn hist(end: u64, secs: u64, f: impl Fn(u64) -> Seen) -> Vec<Seen> {
    (0..=secs / 10).map(|i| f(end - secs + i * 10)).collect()
}

const SLOT_ONLY_REPORTED: Deciding = Deciding {
    slot: false,
    host: true,
};

#[test]
fn a_slot_step_owed_is_given_back_at_once_and_the_hard_reasons_still_step_down() {
    let h = hist(10_000, HOST_UP_S, slow);
    // the slot waits deciding: down, and nothing given back
    assert_eq!(
        decide_rule(&h, 5, 5, None, 10, Owed::default(), Deciding::ALL).map(|s| s.to),
        Some(4)
    );
    // reported only: no step down at the ceiling, and the trial's step given back at the next sample past the gap
    assert_eq!(
        decide_rule(&h, 5, 5, None, 10, Owed::default(), SLOT_ONLY_REPORTED),
        None
    );
    let up = decide_rule(
        &h,
        4,
        5,
        None,
        10,
        Owed::of(Reason::Slot, 1),
        SLOT_ONLY_REPORTED,
    )
    .unwrap();
    assert_eq!((up.to, up.owed), (5, Owed::default()));
    assert!(up.why.starts_with("no other container busy for 10 min, host io full avg300 under 3% for 20 min (1.0% now), build-slot waits only reported, slot-wait-report-only on (26.0 now) and shared memory room"), "{}", up.why);
    // the own reading's give-back, the host's io between its lines so the all-calm up does not hold
    let between = hist(10_000, HOST_UP_S, |at| Seen {
        host300: Some(4.0),
        ..slow(at)
    });
    let up = decide_rule(
        &between,
        4,
        5,
        None,
        10,
        Owed::of(Reason::Slot, 1),
        SLOT_ONLY_REPORTED,
    )
    .unwrap();
    assert_eq!(up.why, "a build-slot step given back (470 T62): build-slot waits only reported, slot-wait-report-only on (26.0 now), no step-down reading held (1 owed)");
    // memory, the process slots and the host's io still step it down
    let short = hist(10_000, 30, |at| Seen {
        mem: Some((9.8, 10.0)),
        ..slow(at)
    });
    let pids = hist(10_000, 30, |at| Seen {
        pids: Some((1100, 2048)),
        ..slow(at)
    });
    let host = hist(10_000, HOST_DOWN_S, |at| Seen {
        host300: Some(6.0),
        ..slow(at)
    });
    for (h, reason) in [
        (short, Reason::Mem),
        (pids, Reason::Pids),
        (host, Reason::Host),
    ] {
        let down = decide_rule(&h, 5, 5, None, 10, Owed::default(), SLOT_ONLY_REPORTED).unwrap();
        assert_eq!((down.to, down.owed), (4, Owed::of(reason, 1)));
        assert!(!down.why.contains("build-slot"), "{}", down.why);
    }
}
