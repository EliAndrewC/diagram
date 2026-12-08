//! THE HOST'S IO REPORTED, NOT DECIDING (470 T119): at 2026-12-05 02:26Z the sampler held the count at 2 on "host io full avg300
//! over 5% for 10 min (13.6% now)", and 470 T118 measured that the line predicts no slower builder and that a step-down does not
//! lower it - the io is this container's own lane gate and tier (`docs/records/measurements/2026-12-04/470-t118-host-io-line/`). With the
//! tiers' knob `host-io-report-only` on, the host's io steps nothing down and holds nothing up; memory, the process slots and a
//! busy container still step the count down.

use serde_json::json;

use super::super::{decide_rule, Adjuster, Deciding, Owed, Reason, Seen, HOST_DOWN_S, HOST_UP_S};
use l7r_shared::builder_auto;

/// A row with every reading calm but the host's io full avg300, 13.6 (02:26Z's), no pool tree held.
fn row() -> serde_json::Value {
    json!({"held": [], "host": {"io_full": [0.0, 0.0, 13.6]}, "others": [],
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
            json!({"host-io-report-only": {"state": state, "why": "470 T118", "who": "E", "utc": "2026-12-05T03:00:00Z"}}).to_string(),
        )
        .unwrap();
    }
    (dir, common)
}

/// The sampler run from a count of 5 (the ceiling) over `HOST_DOWN_S` and a minute, the host's io over its line throughout: what
/// it said.
fn run(common: &std::path::Path) -> Option<String> {
    let end: u64 = 1_796_437_560;
    let mut a = Adjuster::new();
    let mut said = None;
    for at in (end - HOST_DOWN_S - 60..=end).step_by(10) {
        let mut r = row();
        said = a.after(common, &mut r, at, 5, 10).or(said);
    }
    said
}

#[test]
fn with_the_knob_on_the_host_io_steps_nothing_down() {
    // RED FIRST (the old rule): the host's io held over 5% for 10 min steps 5 to 4, the knob unread
    let (_dir, common) = world("adjust-host-report-only-on", Some("on"));
    assert_eq!(run(&common), None);
    assert!(builder_auto::record(&common).is_none());
    // the rule before the knob, off or no entry: the host's io still steps it down
    for knob in [Some("off"), None] {
        let (_dir, common) = world("adjust-host-report-only-off", knob);
        let said = run(&common).unwrap();
        assert!(
            said.contains(
                "builders 5 -> 4 (ceiling 5): host io full avg300 over 5% for 10 min (13.6% now)"
            ),
            "{said}"
        );
    }
}

/// A sample every reading calls calm but the host's io, over its down line (02:26Z's 13.6).
fn hot(at: u64) -> Seen {
    Seen {
        at,
        host300: Some(13.6),
        busy: Vec::new(),
        held: 2,
        slot: None,
        mem: Some((2.6, 10.0)),
        pids: Some((100, 2048)),
        line: None,
    }
}

fn hist(end: u64, secs: u64, f: impl Fn(u64) -> Seen) -> Vec<Seen> {
    (0..=secs / 10).map(|i| f(end - secs + i * 10)).collect()
}

const HOST_ONLY_REPORTED: Deciding = Deciding {
    slot: true,
    host: false,
};

#[test]
fn a_host_step_owed_is_given_back_at_once_and_the_hard_reasons_still_step_down() {
    let h = hist(10_000, HOST_UP_S, hot);
    // the host's io deciding: down
    assert_eq!(
        decide_rule(&h, 5, 5, None, 10, Owed::default(), Deciding::ALL).map(|s| s.to),
        Some(4)
    );
    // reported only: no step down at the ceiling, and the owed host steps given back at the next sample past the gap
    assert_eq!(
        decide_rule(&h, 5, 5, None, 10, Owed::default(), HOST_ONLY_REPORTED),
        None
    );
    let up = decide_rule(
        &h,
        2,
        5,
        None,
        10,
        Owed::of(Reason::Host, 3),
        HOST_ONLY_REPORTED,
    )
    .unwrap();
    assert_eq!((up.to, up.owed), (3, Owed::of(Reason::Host, 2)));
    assert!(up.why.starts_with("no other container busy for 10 min, host io full avg300 only reported, host-io-report-only on (13.6% now), build-slot waits under 6 min a tree-hour for 10 min (none now) and shared memory room"), "{}", up.why);
    // the own reading's give-back: another reason held calm short of its time, so the all-calm up does not hold
    let late = hist(10_000, HOST_UP_S, |at| Seen {
        busy: if at < 10_000 - 300 {
            vec![("other".to_owned(), 9.0, 0.1)]
        } else {
            Vec::new()
        },
        ..hot(at)
    });
    let up = decide_rule(
        &late,
        2,
        5,
        None,
        10,
        Owed::of(Reason::Host, 1),
        HOST_ONLY_REPORTED,
    )
    .unwrap();
    assert_eq!(up.why, "a host-io step given back (470 T62): host io full avg300 only reported, host-io-report-only on (13.6% now), no step-down reading held (1 owed)");
    // memory, the process slots and a busy container still step it down
    let short = hist(10_000, 30, |at| Seen {
        mem: Some((9.8, 10.0)),
        ..hot(at)
    });
    let pids = hist(10_000, 30, |at| Seen {
        pids: Some((1100, 2048)),
        ..hot(at)
    });
    let busy = hist(10_000, 30, |at| Seen {
        busy: vec![("other".to_owned(), 9.0, 0.1)],
        ..hot(at)
    });
    for (h, reason) in [
        (short, Reason::Mem),
        (pids, Reason::Pids),
        (busy, Reason::Busy),
    ] {
        let down = decide_rule(&h, 5, 5, None, 10, Owed::default(), HOST_ONLY_REPORTED).unwrap();
        assert_eq!((down.to, down.owed), (4, Owed::of(reason, 1)));
        assert!(!down.why.contains("host io"), "{}", down.why);
    }
}
