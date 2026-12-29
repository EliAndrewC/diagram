// A poll after a pass that ran nothing rests until a branch tip or a log moves. The runner polls every few seconds, and a whole
// pass at each poll would keep a processor busy for as long as `develop` waits.

use std::cell::Cell;

use super::*;
use crate::snapshot::{polled, Rest};

// One poll at `now`, every check green; `passes` counts the passes, each of which brings the tier's tree first.
fn poll(w: &World, (wait_s, now): (f64, f64), passes: &Cell<usize>, held: &mut Held) -> bool {
    let checks = checks();
    let t = |c: &str| {
        passes.set(passes.get() + 1);
        brought(&w.common, c)
    };
    let make = |_: &Path, _: &str, _: &Path| 0;
    let tier = Tier {
        common: &w.common,
        now: &move || now,
        wait_s,
        checks: &checks,
        tree: &t,
        make: &make,
        push: &no_push,
        mirror: &no_mirror,
        refresh: &refreshed,
        env: &no_env,
        second: None,
    };
    polled(&tier, &mut held.0, &mut held.1).unwrap()
}

// What the runner keeps from one poll to the next.
type Held = (Option<Seen>, Rest);

#[test]
fn a_poll_rests_until_a_tip_or_a_log_moves() {
    let w = World::new("check-rest");
    let (n, mut held) = (Cell::new(0), Held::default());
    // the first pass makes the tier's tree, a line on the pool's log, so one more looks; then polls that look at nothing again
    for _ in 0..2 {
        assert!(!poll(&w, (0.0, 100.0), &n, &mut held));
    }
    let settled = n.get();
    for _ in 0..3 {
        assert!(!poll(&w, (0.0, 100.0), &n, &mut held));
    }
    assert_eq!(n.get(), settled);
    // a line on the pool's log, on the lane's, a repair entry: each read by one pass
    for (k, file) in [
        w.common.join(karo_text::names::POOL_LOG),
        crate::log::path(&w.common),
        crate::repairs::path(&w.common),
    ]
    .iter()
    .enumerate()
    {
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::write(file, "{\"event\":\"x\"}\n").unwrap();
        for _ in 0..2 {
            assert!(!poll(&w, (0.0, 100.0), &n, &mut held));
        }
        assert_eq!(n.get(), settled + k + 1, "{}", file.display());
    }
    // a hand-in: its snapshot runs at the next poll, and the poll after a pass that ran one looks again
    let s = w.hand_in("b.txt");
    assert!(poll(&w, (0.0, 100.0), &n, &mut held));
    assert_eq!(w.tip(DEVELOP), s);
    let ran = n.get();
    assert!(!poll(&w, (0.0, 100.0), &n, &mut held));
    assert_eq!(n.get(), ran + 1);
}

// `check-tier-wait-s` passes with nothing moving: a tip inside it is looked at again at every poll.
#[test]
fn a_tip_inside_its_wait_never_rests() {
    let w = World::new("check-rest-wait");
    let (n, mut held) = (Cell::new(0), Held::default());
    let s = w.hand_in("b.txt");
    assert!(!poll(&w, (60.0, 100.0), &n, &mut held));
    assert!(!poll(&w, (60.0, 130.0), &n, &mut held));
    assert_eq!(n.get(), 2);
    assert!(poll(&w, (60.0, 160.0), &n, &mut held));
    assert_eq!(w.tip(DEVELOP), s);
}

// Where git names no branch, nothing is known to stand still: every poll is the step's own, its error said each time.
#[test]
fn with_no_branch_named_no_poll_rests() {
    let w = World::new("check-rest-none");
    for r in [STAGING, DEVELOP, MAIN] {
        git(&w.root, &["update-ref", "-d", r]);
    }
    assert!(crate::snapshot::rest::marks(&w.common).is_none());
}
