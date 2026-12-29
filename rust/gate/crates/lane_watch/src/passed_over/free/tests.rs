use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};

use karo_lane::pool_hold::category::Covers;
use karo_lane::pool_hold::Held;
use karo_queue::builder_queue::policy::held::Crates;
use karo_queue::builder_queue::Entry;

use super::{Ground, Kept, Moment};

const HELD_AT: &str = "2026-12-28T05:00:00Z";

fn hold(name: &str, reason: &str) -> Held {
    Held {
        name: name.to_owned(),
        reason: reason.to_owned(),
        utc: HELD_AT.to_owned(),
        until: None,
        on: Vec::new(),
        covers: None,
    }
}

fn kept(ground: &Ground, line: &str, open: &[&str], urgent: bool) -> Option<Kept> {
    let held = Entry {
        paths: vec!["scripts/make/lane.mk".to_owned()],
        ..Entry::default()
    };
    let m = Moment {
        at: karo_os::iso::epoch("2026-12-28T06:00:00Z"),
        open: &open.iter().copied().collect::<BTreeSet<_>>(),
        held: &held,
    };
    let lines = BTreeMap::from([("503 T8".to_owned(), line.to_owned())]);
    ground.kept("503 T8", &lines, &m, urgent)
}

fn ground(holds: Vec<Held>) -> Ground {
    Ground {
        holds,
        crates: Crates::default(),
        named: RefCell::default(),
    }
}

// Catches a task counted as passed over that could not have started, and one said to wait on work that is done.
#[test]
fn a_wait_and_a_held_file_keep_a_task_from_starting() {
    let g = ground(Vec::new());
    for (line, open, want) in [
        ("[touches: none] a", vec![], None),
        ("(waits: T3 lands) a", vec!["503 T3"], Some(Kept::Waits)),
        ("(waits: T3 lands) a", vec!["502 T3"], None),
        ("(waits: 2026-12-28T07:00Z) a", vec![], Some(Kept::Waits)),
        ("(waits: 2026-12-28T05:30Z) a", vec![], None),
        (
            "[waits-on: S12] a",
            vec!["standalone S12"],
            Some(Kept::Waits),
        ),
        ("[waits-on: F502.T04] a", vec!["502 T4"], Some(Kept::Waits)),
        ("[waits-on: F502] a", vec!["502 T9"], Some(Kept::Waits)),
        ("[waits-on: F502] a", vec!["501 T9"], None),
        (
            "[touches: scripts/make/lane.mk] a",
            vec![],
            Some(Kept::Files),
        ),
        ("[touches: scripts/make/gm.mk] a", vec![], None),
        (
            "a\n      research: sources, physical",
            vec![],
            Some(Kept::PutOff),
        ),
        ("a\n      research: rendering", vec![], None),
    ] {
        assert_eq!(kept(&g, line, &open, false), want, "{line}");
    }
    // work that blocks others is started beside a held file
    assert_eq!(
        kept(&g, "[touches: scripts/make/lane.mk] a", &[], true),
        None
    );
    let none = BTreeMap::new();
    let open = BTreeSet::new();
    let m = Moment {
        at: 0.0,
        open: &open,
        held: &Entry::default(),
    };
    assert_eq!(g.kept("503 T8", &none, &m, false), None);
}

// Catches a hold of the session's own that makes the figure good, and one in the GM's words that makes it bad.
#[test]
fn only_a_hold_in_the_gm_s_words_or_on_work_they_put_off_excuses_a_task() {
    let theirs = "until the GM asks for it - the GM, 2026-11-26: I do not want to work that feature anytime soon";
    let own = "held until validation is back on (the GM's audit, 2026-12-23)";
    let at = karo_os::iso::epoch("2026-12-28T06:00:00Z");
    let put_off = |h: Held| {
        let g = ground(vec![h]);
        (
            kept(&g, "a", &[], false) == Some(Kept::PutOff),
            g.session_holds("503 T8", at),
        )
    };
    assert_eq!(put_off(hold("503 T08", theirs)), (true, false));
    assert_eq!(put_off(hold("503", theirs)), (true, false));
    assert_eq!(put_off(hold("503 T08", own)), (false, true));
    assert_eq!(put_off(hold("503 T9", theirs)), (false, false));
    let mut later = hold("503 T8", theirs);
    later.utc = "2026-12-28T07:00:00Z".to_owned();
    assert_eq!(put_off(later), (false, false));
    let mut kind = hold("research", "it is off");
    kind.covers = Some(Covers {
        tasks: BTreeSet::from(["503 T08".to_owned()]),
        goes_on: false,
        lifts: String::new(),
    });
    assert_eq!(put_off(kind.clone()), (true, false));
    kind.name = "/docs".to_owned();
    assert_eq!(put_off(kind), (false, true));
}
