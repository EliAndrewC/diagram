//! A STOP ON A STALE SNAPSHOT (477 T511, the round arbiter's ruling `ask:lane-465-stale`): a snapshot batch stopped on a row naming
//! no change of the batch, where `develop` has moved past the batch's snapshot, is ended by the runner as `make lane-end` would end
//! it - nothing landed or ejected, one info line naming the row and `develop`'s newer commit - so the next step forms its changes on
//! `develop`'s tip; a batch so re-formed that stops the same way is the session's stop, never ended a second time.

use super::*;
use crate::runner::run::unowned::develop::REFORMED;

/// The fixture's refusal (`world.rs`'s `RED_LINES`) while the tree holds it.
const PART: &str = "specs/461-x/archive/refuse.md";

/// Lane-465's refusal (`l7r-lane/attempts/lane-465-1.log`, 2026-12-14), cut to its shape: the plan gate's row, naming no change and
/// no file of the batch, and a row beside it naming a file of a change of it (so 477 T151's wait on `develop` does not take it).
const ROWS: &str = "land: refused before anything ran - nothing landed, nothing ticked. Every refusal:
  plan-gate.sh: PLAN GATE: a feature with ticked tasks has no current CLEAR plan review. | specs/480-teapot-prices (plan-r)
  push-checks: sync-with-main: a process ident's directory is incomplete (above) - it said: check-process-idents: a.txt:25: the setting WHOLE cites no process decision
";

/// The lane's `reformed` lines.
fn reformed(w: &World) -> Vec<Value> {
    w.lane()
        .into_iter()
        .filter(|x| x["event"] == REFORMED)
        .collect()
}

#[test]
fn a_stop_on_a_row_naming_no_change_ends_the_batch_once_develop_has_moved_past_its_snapshot() {
    let w = world("lane-stale-snapshot");
    w.staged();
    w.filing(PART, ROWS);
    let one = w.on_develop("T01", "a.txt", "a\n");
    let l = lane_of(&w);
    // develop at the snapshot: the session's stop, as before
    let stop = step(&l).unwrap_err();
    assert!(
        stop.contains("the runner stopped, the batch open"),
        "{stop}"
    );
    // develop moves past the snapshot; the next start's attempt refused the same way ends the batch by itself
    let two = w.on_develop("T02", "b.txt", "b\n");
    assert_eq!(resume(&l, &open(&w), std::slice::from_ref(&one)), Ok(()));
    assert!(log::batches(&w.lane()).iter().all(|b| !b.open()));
    let ended = w
        .lane()
        .into_iter()
        .rfind(|x| x["event"] == "landed")
        .unwrap();
    assert_eq!(
        (&ended["batch"], &ended["landed"]),
        (&json!("lane-1"), &json!([]))
    );
    let said = w
        .lane()
        .into_iter()
        .rfind(|x| x["event"] == "owed")
        .unwrap();
    assert_eq!(said["info"], true, "{said}");
    let line = said["line"].as_str().unwrap();
    assert!(
        line.contains("(first-pass plan-gate.sh: PLAN GATE"),
        "{line}"
    );
    assert!(
        line.contains(&format!(
            "develop has moved past its snapshot to {}",
            &two[..10]
        )),
        "{line}"
    );
    assert_eq!(reformed(&w)[0]["develop"], json!(two));
    assert!(w.lane().iter().all(|x| x["event"] != "eject"));
    // the next step forms the batch on develop's tip; refused the same way, it is the session's stop, never ended again
    let stop = step(&l).unwrap_err();
    assert!(stop.contains("lane: batch lane-2"), "{stop}");
    let three = w.on_develop("T03", "c.txt", "c\n");
    let again = resume(&l, &open(&w), &[one, two, three]).unwrap_err();
    assert!(
        again.contains("the runner stopped, the batch open"),
        "{again}"
    );
    assert_eq!(reformed(&w).len(), 1, "{:?}", w.lane());
}

/// Develop not past the snapshot (unmoved since it froze): the session's stop, as before - every attempt.
#[test]
fn a_stop_on_a_row_naming_no_change_with_develop_at_the_snapshot_stops_as_before() {
    let w = world("lane-stale-unmoved");
    w.staged();
    w.filing(PART, ROWS);
    let one = w.on_develop("T01", "a.txt", "a\n");
    let l = lane_of(&w);
    step(&l).unwrap_err();
    let stop = resume(&l, &open(&w), std::slice::from_ref(&one)).unwrap_err();
    assert!(
        stop.contains("the runner stopped, the batch open"),
        "{stop}"
    );
    assert!(reformed(&w).is_empty());
}
