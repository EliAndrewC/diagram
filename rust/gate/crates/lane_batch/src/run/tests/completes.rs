// A BATCH LANDING NAMES WHAT ITS HAND-INS COMPLETE (461 T250): `make land`'s `T=` names each hand-in's tasks narrowed by its commit's
// `Completes:` and `Leaves open:` lines (`l7r_gate_land::land::hand_in_completed`, 461 T247's reader), so a feature left with no
// task is not on `F=`, and the push's hold and gated merge (`L7R_LAND_TICKS`) read only the tasks completed. The landing ticks
// none of them: a box ticks inside the hand-in that carries its work (TASK_TICK_BRANCH.landing_ticks_nothing, 486 T07), so the
// world's stand-in `make land` ticks nothing either and each box stands on main as its hand-in left it (485 T150: the stand-in
// ticked each `T=` until then, these tests asserting a tick the real landing had stopped writing).

use super::*;

// A measurement completing T03 of its done line `T01,T02,T03` (T01 left open, T02 on both lines): the landing is given `T=T03`, no
// box ticked by it, and the lane is done with the hand-in (its refs deleted, a later step quiet).
// Asserts TASK_TICK_BRANCH.landing_ticks_nothing.
#[test]
fn a_batch_of_a_measurement_lands_only_what_its_message_completes() {
    let w = world("lane-run-batch-completes");
    let message = "461 T01,T02,T03: read\n\nCompletes: T03; T02's trace is done.\nLeaves open: T01 and T02's reruns - filed as 461 T04.\n\nDecisions: none";
    w.hand_in_saying("461", "T01,T02,T03", ("a.txt", "a\n"), message);
    let l = lane_of(&w);
    assert_eq!(step(&l), Ok(true));
    let lines = w.lane();
    let attempt = std::fs::read_to_string(lines[2]["attempt"].as_str().unwrap()).unwrap();
    assert!(attempt.contains("land F=461 T=T03 NOTE="), "{attempt}");
    let boxes = landed::main_boxes(&w);
    assert!(boxes.contains("- [ ] T03 three"), "{boxes}");
    assert!(boxes.contains("- [ ] T01 one"), "{boxes}");
    assert!(boxes.contains("- [ ] T02 two"), "{boxes}");
    assert_eq!(w.origin_holds("a.txt"), "a");
    assert_eq!(w.refs(), "");
    assert_eq!(step(&l), Ok(false));
}

// Beside a fix (no `Completes:` line: every task, as before), a measurement of another feature completing T02 alone: the landing
// names `462:T02`, never `462:T01`.
#[test]
fn a_mixed_batch_narrows_each_hand_in_by_its_own_message() {
    let w = world("lane-run-batch-completes-mixed");
    w.hand_in("461", "T01", "a.txt", "a\n");
    // its rest an open box (461 T03; 462 has no T03): a rest closed would complete T01 (477 T298)
    let message =
        "462 T01,T02: read\n\nCompletes: T02\nLeaves open: T01 -> 461:T03\n\nDecisions: none";
    w.hand_in_saying("462", "T01,T02", ("b.txt", "b\n"), message);
    assert_eq!(step(&lane_of(&w)), Ok(true));
    let lines = w.lane();
    let attempt = std::fs::read_to_string(lines[2]["attempt"].as_str().unwrap()).unwrap();
    assert!(
        attempt.contains("land F=461 462 T=461:T01 462:T02 NOTE="),
        "{attempt}"
    );
    assert!(w
        .origin_holds("specs/461-x/tasks.md")
        .starts_with("- [ ] T01 one\n- [ ] T02"));
    assert_eq!(
        w.origin_holds("specs/462-y/tasks.md"),
        "- [ ] T01 one\n- [ ] T02 two"
    );
}

// A measurement completing nothing (its one task left open) beside a fix of another feature: its feature leaves `F=`, so the
// landing is one feature's (`F=461 T=T01`) - `make land` refuses an `F=` feature `T=` names no task of - and its work lands all the
// same, its task open.
#[test]
fn a_hand_in_completing_nothing_leaves_its_feature_off_the_landing() {
    let w = world("lane-run-batch-completes-none");
    w.hand_in("461", "T01", "a.txt", "a\n");
    let message = "462 T01: read\n\nLeaves open: T01 -> T02\n\nDecisions: none";
    w.hand_in_saying("462", "T01", ("b.txt", "b\n"), message);
    assert_eq!(step(&lane_of(&w)), Ok(true));
    let lines = w.lane();
    let attempt = std::fs::read_to_string(lines[2]["attempt"].as_str().unwrap()).unwrap();
    assert!(attempt.contains("land F=461 T=T01 NOTE="), "{attempt}");
    assert_eq!(w.origin_holds("b.txt"), "b");
    assert_eq!(
        w.origin_holds("specs/462-y/tasks.md"),
        "- [ ] T01 one\n- [ ] T02 two"
    );
    assert!(w.refs().is_empty());
}

// A batch whose every hand-in completes nothing (461 T262): the landing names its filing feature and no task (`F=461 T= NOTE=`), a
// tickless landing `make land` takes under `L7R_LANE_BATCH` - the work lands, nothing is ticked, the lane is done with the hand-in -
// never the done lines' tasks, which ticked a task its message left open.
// Asserts TASK_TICK_BRANCH.landing_ticks_nothing.
#[test]
fn a_batch_completing_nothing_lands_its_work_and_ticks_nothing() {
    let w = world("lane-run-batch-completes-nothing");
    let message = "461 T01: read\n\nLeaves open: T01 -> T02\n\nDecisions: none";
    w.hand_in_saying("461", "T01", ("a.txt", "a\n"), message);
    let l = lane_of(&w);
    assert_eq!(step(&l), Ok(true));
    let lines = w.lane();
    let attempt = std::fs::read_to_string(lines[2]["attempt"].as_str().unwrap()).unwrap();
    assert!(attempt.contains("land F=461 T= NOTE="), "{attempt}");
    assert_eq!(w.origin_holds("a.txt"), "a");
    let boxes = landed::main_boxes(&w);
    assert!(boxes.contains("- [ ] T01 one"), "{boxes}");
    assert_eq!(w.refs(), "");
    assert_eq!(step(&l), Ok(false));
}
