//! A STOP ON A STALE SNAPSHOT (477 T511, the round arbiter's ruling `ask:lane-465-stale`): a snapshot batch stopped on a row naming
//! no change of the batch, where `develop` has moved past the batch's snapshot, is ended by the runner as `make lane-end` would end
//! it - nothing landed or ejected, one info line naming the row and `develop`'s newer commit - so the next step forms its changes on
//! `develop`'s tip; a batch so re-formed that stops the same way is ended again once develop moves past its own snapshot, at the
//! restart, no attempt of it run, the session told (477 T579, the round arbiter's ruling `ask:lane-511-stale`).

use super::*;
use crate::runner::run::unowned::develop::REFORMED;
use crate::runner::run::unowned::past::AGAIN;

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
    // the next step forms the batch on develop's tip; refused the same way, develop at its snapshot, it is the session's stop
    let stop = step(&l).unwrap_err();
    assert!(stop.contains("lane: batch lane-2"), "{stop}");
    // develop moves past it: the restart ends it again, no attempt run, the session told (477 T579, `ask:lane-511-stale`)
    let three = w.on_develop("T03", "c.txt", "c\n");
    assert_eq!(resume(&l, &open(&w), &[one, two, three.clone()]), Ok(()));
    let all = reformed(&w);
    assert_eq!(all.len(), 2, "{:?}", w.lane());
    assert_eq!(
        (&all[1]["develop"], &all[1]["again"]),
        (&json!(three), &json!(true))
    );
    let said = w
        .lane()
        .into_iter()
        .rfind(|x| x["event"] == "owed")
        .unwrap();
    assert!(said.get("info").is_none(), "{said}");
    assert!(said["line"].as_str().unwrap().contains(AGAIN), "{said}");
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

/// THE RE-FORMED BATCH REFUSED AGAIN (477 T579, the round arbiter's ruling `ask:lane-511-stale`): lane-510's changes re-formed as
/// lane-511 on develop's tip, refused there on the same foreign rows, and every restart ran lane-511's frozen snapshot again (5
/// attempts, the runner dead 3 times in an hour, nothing landed) though develop had answered them. A two-change batch re-formed
/// once and stopped so is ended again once develop moves past its snapshot - at the restart, no attempt of the old snapshot run -
/// and its changes land on the tip that answered the rows.
#[test]
fn a_re_formed_two_change_batch_refused_on_a_foreign_row_develop_has_since_answered_is_ended_at_the_restart(
) {
    let w = world("lane-stale-again");
    w.staged();
    w.filing(PART, ROWS);
    let one = w.on_develop("T01", "a.txt", "a\n");
    let two = w.on_develop("T02", "b.txt", "b\n");
    let l = lane_of(&w);
    step(&l).unwrap_err();
    // develop moves: the first batch ended, re-formed on its tip, refused there the same way (lane-510, lane-511)
    let three = w.on_develop("T03", "c.txt", "c\n");
    let set = [one.clone(), two.clone(), three];
    resume(&l, &open(&w), &set[..2]).unwrap();
    let stop = step(&l).unwrap_err();
    assert!(stop.contains("lane: batch lane-2"), "{stop}");
    let runs = |w: &World| {
        w.lane()
            .iter()
            .filter(|x| x["event"] == "run" && x["batch"] == "lane-2")
            .count()
    };
    assert_eq!(runs(&w), 1);
    // develop answers the rows: the restart ends lane-2, its frozen snapshot not run again
    let answer = w.removed_on_develop(PART);
    resume(&l, &open(&w), &set).unwrap();
    assert_eq!(runs(&w), 1, "{:?}", w.lane());
    assert!(log::batches(&w.lane()).iter().all(|b| !b.open()));
    let again = reformed(&w);
    assert_eq!(again.len(), 2, "{:?}", w.lane());
    assert_eq!(
        (&again[1]["batch"], &again[1]["develop"]),
        (&json!("lane-2"), &json!(answer))
    );
    assert!(w.lane().iter().all(|x| x["event"] != "eject"));
    // the next step forms the changes on develop's tip, which answers the rows, and lands them
    assert_eq!(step(&l), Ok(true));
    let last = w
        .lane()
        .into_iter()
        .rfind(|x| x["event"] == "landed")
        .unwrap();
    assert_eq!(last["batch"], "lane-3");
    let landed: Vec<&str> = last["landed"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(Value::as_str)
        .collect();
    assert!(
        landed.contains(&one.as_str()) && landed.contains(&two.as_str()),
        "{last}"
    );
}

/// AN ATTEMPT RUN ON A SNAPSHOT DEVELOP HAS LEFT (477 T511, `unowned::past`'s `ended`): the stop's `stale-stop` line spent by a
/// later attempt (its `run` line written, the runner killed before it ended), so the restart runs the attempt again; refused the
/// same way with develop past the snapshot, that attempt ends the batch itself - nothing landed or ejected, its `reformed` line
/// naming develop's tip.
#[test]
fn an_attempt_refused_on_a_row_naming_no_change_with_develop_past_its_snapshot_ends_the_batch() {
    let w = world("lane-stale-attempt");
    w.staged();
    w.filing(PART, ROWS);
    let one = w.on_develop("T01", "a.txt", "a\n");
    let l = lane_of(&w);
    step(&l).unwrap_err();
    // a later attempt began and its runner died: its `run` line spends the stop's stale line
    l.append("run", &json!({"batch": "lane-1", "n": 2, "code": -1}))
        .unwrap();
    let two = w.on_develop("T02", "b.txt", "b\n");
    assert_eq!(resume(&l, &open(&w), std::slice::from_ref(&one)), Ok(()));
    assert!(log::batches(&w.lane()).iter().all(|b| !b.open()));
    let all = reformed(&w);
    assert_eq!(all.len(), 1, "{:?}", w.lane());
    assert_eq!(
        (&all[0]["batch"], &all[0]["develop"], &all[0]["again"]),
        (&json!("lane-1"), &json!(two), &json!(false))
    );
    assert!(w.lane().iter().all(|x| x["event"] != "eject"));
}
