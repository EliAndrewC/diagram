//! THE GATES OF A REVIEWED BATCH THE GATE LOCK REFUSED (feature 464 T88; `runner/run/gate_lock.rs`): the gate beside an owed tier
//! review refused by the lane's tree's gate lock is read neither green nor red - its `beside` line dropped, the attempt's landing
//! gating afresh - and a red review's gated attempt refused so waits the live holder out and runs again, never read as a red.

use super::*;
use crate::runner::run::tests::busy_gate::lock_lines;

/// [`review_world_with`] whose landing and gate read the `lock-at` counter ([`lock_lines`]) before [`GAP`].
fn lock_world(tag: &str) -> World {
    review_world_with(tag, &format!("{}{GAP}", lock_lines("lock-at")))
}

#[test]
fn a_gate_beside_the_review_the_gate_lock_refused_is_dropped_and_a_clear_reply_lands_the_batch_by_its_own_gate(
) {
    let w = lock_world("lane-beside-gate-lock");
    let one = w.on_develop("T01", "a.txt", "a\n");
    std::fs::write(w.common.join("lock-at"), "0").unwrap();
    let l = lane_of(&w);
    assert_eq!(step(&l), Ok(true));
    let beside = of(&w, "beside");
    assert_eq!(beside.len(), 1, "{:?}", w.events());
    assert_eq!(beside[0]["dropped"], true);
    record(&w, "lane-1", "read it.\nVERDICT: CLEAR\n");
    assert_eq!(step(&l), Ok(true));
    let landed = of(&w, "landed");
    assert_eq!(landed[0]["landed"], json!([one]), "{:?}", w.events());
    assert!(of(&w, "eject").is_empty());
}

#[test]
fn a_red_review_s_gated_attempt_the_gate_lock_refused_waits_its_holder_out_and_is_never_read_red() {
    let w = lock_world("lane-gated-gate-lock");
    w.on_develop("T01", "a.txt", "a\n");
    let two = w.on_develop("T02", "b.txt", "b\n");
    // the gate beside the review refused, so the red reply's attempt gates afresh - and is refused in its turn
    std::fs::write(w.common.join("lock-at"), "0").unwrap();
    let l = lane_of(&w);
    assert_eq!(step(&l), Ok(true));
    assert_eq!(of(&w, "beside")[0]["dropped"], true);
    record(
        &w,
        "lane-1",
        &format!("FINDING {} | scope | dependent: no | occurred: no | the empty case\nVERDICT: FINDINGS\n", &two[..10]),
    );
    std::fs::write(w.common.join("lock-at"), "0").unwrap();
    assert_eq!(step(&l), Ok(true));
    let again = of(&w, "again");
    assert_eq!(again.len(), 1, "{:?}", w.events());
    assert_eq!(again[0]["why"], "gate");
    // the attempt run again: the review's finding goes to its one fix-up, nothing ejected
    assert_eq!(of(&w, "fixup").len(), 1, "{:?}", w.events());
    assert!(of(&w, "eject").is_empty());
}
