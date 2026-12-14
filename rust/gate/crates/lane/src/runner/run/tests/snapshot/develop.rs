//! A FIRST-PASS ROW DEVELOP ANSWERS (477 T151; the round arbiter's ruling `ask:t151-hold-three-occurrences`): a snapshot batch's
//! first pass refused on rows naming no change and no file of the batch waits on `develop`, never run again on its frozen snapshot;
//! once `develop` moves, those rows' checks run once on its tip - passing there, the batch ends and re-forms on it by itself (once);
//! refused there too, or refused again on the re-formed batch, it waits for the session's hold-and-ask, no hand-in running it again.
//! A row naming a change of the batch beside it stops the runner as before (`unowned.rs`'s
//! `a_stop_on_a_pathless_row_names_the_change_a_row_beside_it_names`).

use super::*;
use crate::runner::run::unowned::develop::{REFORMED, WAIT};

/// Lane-292's record row alone (`l7r-lane/attempts/lane-292-1.log`, 2026-12-07): it names no change and no file of the batch.
const PATHLESS: &str = "land: refused before anything ran - nothing landed, nothing ticked. Every refusal:
  entry-gate.sh: RECORD GATE: the delta owes record checks that have no answer at the content being pushed. | record-owed: 4 unit(s) owed | translation-check:0018#wuhurec-wanchun-5  - a translated quotation is new or changed | (+13 more line(s)) | RECORD_CHECKS_OK=\"<why>\" every unit.
";

/// The tracked file whose text the stand-in landing's refusal is, while the tree holds it (`world.rs`'s `RED_LINES`).
const PART: &str = "specs/461-x/archive/refuse.md";

impl World {
    /// The lane's lines of `event`.
    fn of_event(&self, event: &str) -> Vec<Value> {
        self.lane()
            .into_iter()
            .filter(|x| x["event"] == event)
            .collect()
    }

    /// The `run` lines of batch `id`.
    fn runs_of(&self, id: &str) -> usize {
        self.lane()
            .iter()
            .filter(|x| x["event"] == "run" && x["batch"] == id)
            .count()
    }

    /// The first passes the stand-in ran alone (`world.rs`'s `FIRST_LINES`).
    fn first_passes(&self) -> usize {
        std::fs::read_to_string(self.common.join("first-passes"))
            .unwrap_or_default()
            .lines()
            .count()
    }
}

/// A batch refused on [`PATHLESS`] at its first attempt: the world, its one change, and the stop.
fn refused(tag: &str) -> (World, String, String) {
    let w = world(tag);
    w.staged();
    w.filing(PART, PATHLESS);
    let one = w.on_develop("T01", "a.txt", "a\n");
    let stop = step(&lane_of(&w)).unwrap_err();
    (w, one, stop)
}

/// The first fixture: lane-375's case (`ask:lane-375-plan-gate-answered-on-develop`, 2026-12-10), the row answered on `develop`
/// after the refusal - the batch waits while `develop` stands, then re-forms on its tip by itself and lands.
#[test]
fn a_pathless_row_develop_answers_re_forms_the_batch_once_by_itself_and_lands_it() {
    let (w, one, stop) = refused("lane-develop-answers");
    assert!(
        stop.contains("a row naming no change of the batch and no file of it"),
        "{stop}"
    );
    assert!(
        stop.contains("waits for develop to move past its snapshot"),
        "{stop}"
    );
    let l = lane_of(&w);
    // a hand-in starts the runner again, develop unmoved: nothing runs on the frozen snapshot
    resume(&l, &open(&w), std::slice::from_ref(&one)).unwrap();
    assert_eq!(w.runs_of("lane-1"), 1);
    assert_eq!(w.first_passes(), 0);
    // develop answers it: the rows re-checked once on its tip, the batch ended and re-formed there by itself
    let answer = w.removed_on_develop(PART);
    resume(&l, &open(&w), std::slice::from_ref(&one)).unwrap();
    assert_eq!(w.first_passes(), 1);
    let reformed = w.of_event(REFORMED);
    assert_eq!(reformed.len(), 1, "{:?}", w.lane());
    assert_eq!(reformed[0]["develop"], json!(answer));
    assert_eq!(
        reformed[0]["rows"],
        json!(["first-pass entry-gate.sh: RECORD GATE: the delta owes record checks that have no answer at the content being pushed. | record-owed:"])
    );
    let said = w.owed().pop().unwrap();
    assert!(
        said.contains(&format!("develop's tip {} answers it", &answer[..10])),
        "{said}"
    );
    assert!(said.contains("re-forms on it by itself"), "{said}");
    assert!(log::batches(&w.lane()).iter().all(|b| !b.open()));
    // the next step forms the batch on develop's tip, which lands the change
    assert_eq!(step(&l), Ok(true));
    let last = w.of_event("landed").pop().unwrap();
    assert_eq!(
        (&last["batch"], &last["landed"]),
        (&json!("lane-2"), &json!([one]))
    );
    assert!(w.lane().iter().all(|x| x["event"] != "eject"));
}

/// The second fixture: `develop`'s tip refuses the rows too - the batch waits, the session woken once for its hold-and-ask, no
/// hand-in running it; each later tip is re-checked once, and the first that answers re-forms it (lane-369, 2026-12-09: 8
/// attempts over about 100 minutes, each a hand-in's restart into the same refusal).
#[test]
fn a_pathless_row_develop_s_tip_refuses_too_waits_with_no_hand_in_running_it_until_a_tip_answers_it(
) {
    let (w, one, _) = refused("lane-develop-refuses");
    let l = lane_of(&w);
    std::fs::write(w.common.join("refuse"), PATHLESS).unwrap();
    let two = w.on_develop("T02", "b.txt", "b\n");
    let stop = resume(&l, &open(&w), std::slice::from_ref(&one)).unwrap_err();
    assert!(
        stop.contains(&format!("develop's tip {} refuses it too", &two[..10])),
        "{stop}"
    );
    assert!(stop.contains("`make arbiter-ask`"), "{stop}");
    assert_eq!(w.first_passes(), 1);
    let waits = w.of_event(WAIT);
    assert_eq!(waits.last().unwrap()["state"], "refused", "{:?}", w.lane());
    // a later hand-in starts the runner again, develop unmoved: nothing runs, the batch still open
    resume(&l, &open(&w), std::slice::from_ref(&one)).unwrap();
    assert_eq!((w.runs_of("lane-1"), w.first_passes()), (1, 1));
    // develop moves on, still unanswered: that tip re-checked once, quietly - no stop, no attempt, the session not woken again
    let three = w.on_develop("T03", "c.txt", "c\n");
    let said = w.owed().len();
    resume(&l, &open(&w), std::slice::from_ref(&one)).unwrap();
    assert_eq!((w.runs_of("lane-1"), w.first_passes()), (1, 2));
    assert_eq!(w.owed().len(), said);
    assert_eq!(w.of_event(WAIT).last().unwrap()["develop"], json!(three));
    assert!(w.of_event(REFORMED).is_empty());
    assert_eq!(open(&w).id, "lane-1");
    // record-owed answers the row on develop: the next tip re-forms the batch by itself, and every change lands
    std::fs::remove_file(w.common.join("refuse")).unwrap();
    let answer = w.removed_on_develop(PART);
    resume(&l, &open(&w), std::slice::from_ref(&one)).unwrap();
    assert_eq!(w.of_event(REFORMED)[0]["develop"], json!(answer));
    assert_eq!(step(&l), Ok(true));
    let last = w.of_event("landed").pop().unwrap();
    assert_eq!(
        (&last["batch"], &last["landed"]),
        (&json!("lane-2"), &json!([one, two, three]))
    );
}

/// The rebuild is once: the batch re-formed on `develop`'s tip, refused again on a row naming no change and no file, is not
/// re-formed a second time - it waits, no hand-in running it, each later tip re-checked once, and the tip that answers it wakes
/// the session once, ending the wait.
#[test]
fn a_re_formed_batch_refused_again_on_a_pathless_row_is_not_re_formed_twice() {
    let (w, one, _) = refused("lane-develop-rebuilt");
    let l = lane_of(&w);
    // develop moves, still holding the refusing part, which the stand-in's first pass alone does not read
    let two = w.on_develop("T02", "b.txt", "b\n");
    resume(&l, &open(&w), std::slice::from_ref(&one)).unwrap();
    assert_eq!(w.of_event(REFORMED).len(), 1);
    let stop = step(&l).unwrap_err();
    assert!(stop.contains("batch lane-2"), "{stop}");
    assert!(stop.contains("not re-formed again"), "{stop}");
    assert_eq!(w.of_event(WAIT).last().unwrap()["state"], "rebuilt");
    // a hand-in starts the runner again, develop unmoved: nothing runs
    let set = [one, two];
    resume(&l, &open(&w), &set).unwrap();
    assert_eq!((w.runs_of("lane-2"), w.first_passes()), (1, 1));
    // a later tip still refusing: re-checked once, quietly
    std::fs::write(w.common.join("refuse"), PATHLESS).unwrap();
    w.on_develop("T03", "c.txt", "c\n");
    let said = w.owed().len();
    resume(&l, &open(&w), &set).unwrap();
    assert_eq!(
        (w.runs_of("lane-2"), w.first_passes(), w.owed().len()),
        (1, 2, said)
    );
    // a tip that answers it: the session woken once, never a second re-form, and the wait over
    std::fs::remove_file(w.common.join("refuse")).unwrap();
    let answer = w.removed_on_develop(PART);
    resume(&l, &open(&w), &set).unwrap();
    let woke = w.owed().pop().unwrap();
    assert!(
        woke.contains(&format!("develop's tip {} answers it", &answer[..10])),
        "{woke}"
    );
    assert!(woke.contains("`make lane-end BATCH=lane-2`"), "{woke}");
    assert_eq!(w.of_event(WAIT).last().unwrap()["state"], "answered");
    assert_eq!(w.of_event(REFORMED).len(), 1);
    w.on_develop("T04", "d.txt", "d\n");
    resume(&l, &open(&w), &set).unwrap();
    assert_eq!((w.runs_of("lane-2"), w.first_passes()), (1, 3));
    assert_eq!(open(&w).id, "lane-2");
}

/// The third fixture: a row beside the pathless one names a change of the batch (lane-292's push-checks row on 454 T17's
/// `client.rs:25`) - refused as today: the runner stopped naming that change, no wait on `develop`, and a resume runs the batch's
/// attempt again (477 T153's stop) - which, `develop` moved past the snapshot, ends the batch to re-form on its tip, no re-check run
/// (477 T511, `stale.rs`).
#[test]
fn a_row_beside_naming_a_batch_change_is_refused_as_today_with_no_wait_on_develop() {
    let w = world("lane-develop-beside");
    w.staged();
    let text = format!(
        "{PATHLESS}  push-checks: sync-with-main: a process ident's directory is incomplete (above) - it said: check-process-idents: a.txt:25: the setting WHOLE cites no process decision\n"
    );
    w.filing(PART, &text);
    let one = w.on_develop("T01", "a.txt", "a\n");
    let l = lane_of(&w);
    let stop = step(&l).unwrap_err();
    assert!(
        stop.contains(&format!(" names the batch's {}", &one[..10])),
        "{stop}"
    );
    assert!(!stop.contains("waits for develop"), "{stop}");
    assert!(w.of_event(WAIT).is_empty());
    w.on_develop("T02", "b.txt", "b\n");
    resume(&l, &open(&w), std::slice::from_ref(&one)).unwrap();
    assert_eq!((w.runs_of("lane-1"), w.first_passes()), (2, 0));
    assert!(w.of_event(WAIT).is_empty());
    assert_eq!(w.of_event(REFORMED)[0]["past"], true);
}
