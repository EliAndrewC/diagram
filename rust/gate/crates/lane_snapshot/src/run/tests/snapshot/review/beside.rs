// THE GATE BESIDE THE REVIEW WHILE MAIN MOVES (feature 464 T66, 468 T166): stopped once `origin/main` holds the batch's every change,
// run to its end where it does not. What the step does with that gate is `snapshot/review/step.rs`'s and `gate.rs`'s unit tests
// (491 T04), its wiring `review.rs`'s kept end-to-end test.

use super::*;

// The gate's stand-in whose run main overtakes (468 T166): where the common directory names a commit in `main-takes`, it is pushed
// to `origin/main` (the GM's direct route mid-gate) and the gate "runs" on for up to 20 s, writing `ran-out` if nothing stops it.
const OVERTAKEN: &str = "\t@c=$$(git rev-parse --path-format=absolute --git-common-dir); if [ -f \"$$c/main-takes\" ]; then git push -q origin \"$$(cat \"$$c/main-takes\"):main\"; i=0; while [ $$i -lt 200 ]; do sleep 0.1; i=$$((i+1)); done; echo out > \"$$c/ran-out\"; fi\n";

// The lane's environment: origin/main read every 0.1 s while a gate runs beside the review.
fn main_fast(key: &str) -> Option<String> {
    (key == l7r_gate_lane_batch::run::stream::MAIN_KNOB).then(|| "0.1".to_owned())
}

// RED FIRST (468 T166; lane-72, -73, -100 and -103 gated 2.3 to 11.2 minutes past main's move, 468 T162's report): main takes the
// batch's every change while the gate beside its owed review runs - the gate is stopped and the batch ends as superseded, its
// `beside` line dropped, no `run` line, nothing landed by the lane.
#[test]
fn a_gate_beside_the_review_stops_once_main_takes_every_change_and_the_batch_ends_superseded() {
    let w = review_world_with("lane-beside-overtaken", OVERTAKEN);
    let one = w.on_develop("T01", "a.txt", "a\n");
    let two = w.on_develop("T02", "b.txt", "b\n");
    std::fs::write(w.common.join("main-takes"), &two).unwrap();
    let l = Lane {
        env: &main_fast,
        ..lane_of(&w)
    };
    let began = std::time::Instant::now();
    assert_eq!(step(&l), Ok(true));
    assert!(
        began.elapsed().as_secs_f64() < 15.0,
        "{:?}",
        began.elapsed()
    );
    std::thread::sleep(std::time::Duration::from_millis(300));
    assert!(!w.common.join("ran-out").exists());
    assert_eq!(w.events(), ["batch", "owed", "beside", "landed", "owed"]);
    let beside = &of(&w, "beside")[0];
    assert_eq!(beside["dropped"], true);
    assert_eq!(beside["superseded"], true);
    let landed = &of(&w, "landed")[0];
    assert_eq!(landed["landed"], json!([]));
    assert_eq!(landed["ended"]["why"], "superseded");
    assert_eq!(landed["ended"]["on_main"], json!([one, two]));
    let owed = w.owed();
    let last = owed.last().unwrap();
    assert!(
        last.contains("ended by the lane's runner as superseded")
            && last.contains("its tier review is owed no more")
            && last.contains("its gate beside the review stopped"),
        "{owed:?}"
    );
    assert!(of(&w, "run").is_empty() && of(&w, "push").is_empty());
    assert!(log::batches(&w.lane()).pop().is_some_and(|b| !b.open()));
}

// The gate's stand-in that runs 0.5 s and passes, main read beside it the while.
const SLOW: &str = "\t@sleep 0.5\n";

// Main read while the gate beside the review runs, but holding none of the batch's changes: the gate runs to its end and is read,
// the batch still awaiting its review (468 T166's other side).
#[test]
fn a_gate_beside_the_review_runs_on_while_main_holds_not_every_change() {
    let w = review_world_with("lane-beside-not-overtaken", SLOW);
    w.on_develop("T01", "a.txt", "a\n");
    let l = Lane {
        env: &main_fast,
        ..lane_of(&w)
    };
    assert_eq!(step(&l), Ok(true));
    assert_eq!(w.events(), ["batch", "owed", "beside"]);
    let beside = &of(&w, "beside")[0];
    assert_ne!(beside["dropped"], true);
    assert_eq!(open(&w).state.to_string(), "awaiting its tier review");
}
