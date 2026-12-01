//! The change runner's arm for `Attempt::Unowned` (468 T11), reached by no test before 468 T22.

use serde_json::json;

use super::{lane_of, step, world};

/// The change runner's own end on a refusal of files no change holds (468 T11's `Attempt::Unowned`), met where the batch's line
/// is a snapshot's - which only `snapshot`'s runner writes, so reached here by that line written by hand (468 T22): the batch ends,
/// nothing ejected, its unowned line and its `landed` line written, the runner not stopped.
#[test]
fn a_refusal_on_unowned_files_ends_the_change_runner_s_batch_where_its_line_is_a_snapshot_s() {
    let w = world("lane-run-unowned");
    w.hand_in("461", "T01", "a.txt", "a\n");
    let row = "push-checks: /specs/461-x/spec.md:3: task id T01 is taken";
    let refusal = format!("land: refused before anything ran - nothing landed, nothing ticked. Every refusal:\n  {row}\n");
    std::fs::write(w.common.join("refuse"), refusal).unwrap();
    let l = lane_of(&w);
    let line = json!({"batch": "lane-9", "mode": "snapshot", "snapshot": "d1"});
    l.append("batch", &line).unwrap();
    let changes = super::super::all_hand_ins(&w.common);
    assert_eq!(super::super::run_batch(&l, "lane-9", &changes), Ok(()));
    let lines = w.lane();
    assert!(lines
        .iter()
        .any(|x| x["event"] == super::super::unowned::EVENT && x["batch"] == "lane-9"));
    assert!(lines
        .iter()
        .any(|x| x["event"] == "landed" && x["batch"] == "lane-9"));
    assert!(lines
        .iter()
        .all(|x| x["event"] != "eject" && x[crate::wake::STOPPED] != true));
}

/// The change runner's stop on the same row, its batch line a change batch's: the runner stopped, the batch open, each file the
/// row names said with its owner (468 T11's line, reached by no test with a file named before 468 T22).
#[test]
fn a_refusal_on_unowned_files_stops_a_change_batch_naming_each_file_and_its_owner() {
    let w = world("lane-run-unowned-stop");
    w.hand_in("461", "T01", "a.txt", "a\n");
    let row = "push-checks: /specs/461-x/spec.md:3: task id T01 is taken";
    let refusal = format!("land: refused before anything ran - nothing landed, nothing ticked. Every refusal:\n  {row}\n");
    std::fs::write(w.common.join("refuse"), refusal).unwrap();
    let err = step(&lane_of(&w)).unwrap_err();
    let named = ") - feature 461-x's spec: specs/461-x/spec.md - the runner stopped";
    assert!(err.contains(named), "{err}");
}
