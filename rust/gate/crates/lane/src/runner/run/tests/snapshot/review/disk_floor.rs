// THE GATES OF A REVIEWED BATCH THE DISK FLOOR REFUSED (feature 477 T755; `runner/run/disk_floor.rs`): the gate beside an owed tier
// review refused by the build cache's disk floor is read neither green nor red - its `beside` line dropped, the attempt's landing
// gating afresh - and a red review's gated attempt refused so stops the runner with the batch open, never read as a red. WHY: 477
// T664 r604 read the floor at the landing alone; lane-569 (2026-12-17) halved 24 changes on four floor refusals.

use super::*;
use crate::runner::run::tests::disk_floor::floor_lines;

// [`review_world_with`] whose landing and gate read the `floor-at` counter ([`floor_lines`]) before [`GAP`].
fn floor_world(tag: &str) -> World {
    review_world_with(tag, &format!("{}{GAP}", floor_lines("floor-at")))
}

#[test]
fn a_gate_beside_the_review_the_disk_floor_refused_is_dropped_and_a_clear_reply_lands_the_batch_by_its_own_gate(
) {
    let w = floor_world("lane-beside-floor");
    let one = w.on_develop("T01", "a.txt", "a\n");
    std::fs::write(w.common.join("floor-at"), "0").unwrap();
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
fn a_red_review_s_gated_attempt_the_disk_floor_refused_stops_the_runner_and_is_never_read_red() {
    let w = floor_world("lane-gated-floor");
    w.on_develop("T01", "a.txt", "a\n");
    let two = w.on_develop("T02", "b.txt", "b\n");
    // the gate beside the review refused, so the red reply's attempt gates afresh - and is refused in its turn
    std::fs::write(w.common.join("floor-at"), "0").unwrap();
    let l = lane_of(&w);
    assert_eq!(step(&l), Ok(true));
    assert_eq!(of(&w, "beside")[0]["dropped"], true);
    record(
        &w,
        "lane-1",
        &format!("FINDING {} | scope | dependent: no | occurred: no | the empty case\nVERDICT: FINDINGS\n", &two[..10]),
    );
    std::fs::write(w.common.join("floor-at"), "0").unwrap();
    let err = step(&l).unwrap_err();
    assert!(err.contains("disk floor"), "{err}");
    assert!(of(&w, "fixup").is_empty(), "{:?}", w.events());
    assert!(of(&w, "eject").is_empty());
    assert!(repairs::read(&w.common).is_empty());
}
