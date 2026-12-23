// The gates of a reviewed batch that the disk floor refused (`rust/gate/crates/lane_batch/src/run/disk_floor.rs`): the gate beside
// an owed tier review refused by the build cache's disk floor is read neither green nor red - its `beside` line dropped
// (`review/gate.rs`'s `marks`) - and a red review's gated attempt refused so stops the runner with the batch open. Read as a red, a
// floor refusal would have the batch halved for a fault no change holds.

use super::*;

// [`review_world_with`] whose landing and gate read the `floor-at` counter ([`floor_lines`]) before [`GAP`].
fn floor_world(tag: &str) -> World {
    review_world_with(tag, &format!("{}{GAP}", floor_lines("floor-at")))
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
