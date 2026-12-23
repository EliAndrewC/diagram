// A prefix red on another case of the snapshot's hook suite (check-3479, 2026-12-21): T01 handed in with three changes after it, the
// snapshot red on the suite's case 1 and the bisection's first prefix on its case 12. The search ends there and the snapshot is run
// again: held where case 1 is red twice - one owed line, nothing ejected, nothing run until `staging` moves, and the next snapshot
// green moves `develop` - and promoted where it is not.

use std::cell::RefCell;
use std::path::Path;

use l7r_gate_core::ci::fixtures::{git, put};
use serde_json::Value;

use super::{handed, World, DEVELOP, STAGING};

// The tier's one check.
const CHECK: &str = "hooks-test";

// One commit of `file` on `staging`'s tip.
fn later(w: &World, file: &str) {
    let lane = w.lane();
    git(&lane, &["checkout", "-q", "--detach", STAGING]);
    put(&lane, file, "later\n");
    git(&lane, &["add", "-A"]);
    git(&lane, &["commit", "-qm", &format!("900: {file}")]);
    git(&lane, &["update-ref", STAGING, "HEAD"]);
}

// T01 handed in and three changes after it.
fn world(tag: &str) -> World {
    let w = World::new(tag);
    handed(&w.hand_in());
    for n in ["two", "three", "four"] {
        later(&w, &format!("notes/{n}.txt"));
    }
    w
}

// One step of the tier, its runs red in `cases` of the suite in turn and green past them: the tip each run
// stood on.
fn step(w: &World, cases: &[&str]) -> Vec<String> {
    let ran = RefCell::new(Vec::new());
    let run = |tree: &Path, _: &str| {
        let n = ran.borrow().len();
        ran.borrow_mut().push(git(tree, &["rev-parse", "HEAD"]));
        cases.get(n).map_or((0, String::new()), |case| {
            (
                1,
                format!("HOOK TESTS FAILED: l7r-gate.sh.1 (whole log kept: /x)\n  FAIL  {case}\n"),
            )
        })
    };
    w.promote_check(CHECK, &run);
    ran.into_inner()
}

fn lines(w: &World, event: &str) -> Vec<Value> {
    let all = crate::log::read(&w.common).to_vec();
    all.into_iter().filter(|x| x["event"] == event).collect()
}

fn owed_stray(w: &World) -> usize {
    let owed = lines(w, "owed");
    owed.iter().filter(|l| l["why"] == "stray").count()
}

// Nothing ejected: no line of one, no repair filed, T01 ticked on `staging` still.
fn nothing_ejected(w: &World) {
    assert!(lines(w, "eject").is_empty());
    assert!(l7r_lane::lane_log::write::repairs(&w.common).is_empty());
    assert!(w.ticked_at(STAGING, "T01"));
}

#[test]
fn the_same_case_red_twice_holds_the_snapshot_until_staging_moves() {
    let w = world("flow-stray-held");
    let (before, snapshot) = (w.tip(DEVELOP), w.tip(STAGING));
    let ran = step(&w, &["case 1", "case 12", "case 1"]);
    assert_eq!(ran.len(), 3, "the snapshot, one prefix, the run again");
    assert_eq!((&ran[0], &ran[2]), (&snapshot, &snapshot));
    assert_ne!(ran[1], snapshot);
    assert_eq!(lines(&w, "rerun")[0]["reproduced"], true);
    assert_eq!(owed_stray(&w), 1);
    nothing_ejected(&w);
    assert_eq!(w.tip(STAGING), snapshot);
    assert_eq!(w.tip(DEVELOP), before);
    // the tier's next step runs nothing and says nothing more
    assert!(step(&w, &[]).is_empty());
    assert_eq!(owed_stray(&w), 1);
    assert_eq!(w.tip(DEVELOP), before);
    // a later hand-in's snapshot, the suite green, moves `develop` past all of them
    later(&w, "notes/five.txt");
    assert_eq!(step(&w, &[]), [w.tip(STAGING)]);
    assert_eq!(w.tip(DEVELOP), w.tip(STAGING));
    nothing_ejected(&w);
}

#[test]
fn a_red_that_does_not_come_back_on_the_run_again_is_promoted() {
    let w = world("flow-stray-green");
    let snapshot = w.tip(STAGING);
    let ran = step(&w, &["case 1", "case 12"]);
    assert_eq!(ran.len(), 3, "the snapshot, one prefix, the run again");
    assert_eq!((&ran[0], &ran[2]), (&snapshot, &snapshot));
    assert_eq!(lines(&w, "rerun")[0]["reproduced"], false);
    assert_eq!(owed_stray(&w), 0);
    nothing_ejected(&w);
    assert_eq!(w.tip(DEVELOP), snapshot);
    assert!(w.ticked_at(DEVELOP, "T01"));
}
