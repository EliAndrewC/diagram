//! A LANDING REFUSAL THAT IS NO CHANGE'S RED, end to end (feature 461 T109; T117's halving part; the round arbiter's ruling on
//! `ask:lane-T301`): a first-pass HOLD - a started task's mark holding the landing until that task lands - leaves the changes it
//! holds waiting, never ejected, whether the set it refuses is the batch's first or a halving's half, and the rest runs; once only
//! held changes are left the batch ends and the runner goes on, putting them off until `origin/main` moves or the recheck is due (461 T123). A refusal BEFORE THE TICKS,
//! after a green gate, stops the runner with the batch open: no halving, no ejection, no pin.

use super::*;
use crate::runner::run::snapshot::HOLD_RECHECK_S;

/// Batch 461-5 attempt 3's row (`l7r-lane/attempts/461-5-3.log`, 2026-11-28), cut, its tasks and path the world's: T09 the started
/// task, T01 the change it holds, `f/T01.txt` the path the old reading placed it by.
const HOLD: &str = "land: refused before anything ran - nothing landed, nothing ticked. Every refusal:
  held by T09 [bugfix] a test that never ends  <- started (make task-start), its edit of f/T01.txt in this push: land it with make land F=461 T=T09 - and T01 cannot land beside it (451 T101): T01 was never started in this clone (make task-start F=461 T=T01); f/T01.txt in the delta holds T09's edit of 2026-11-28T11:49:10.260Z, not theirs - land them together (make land F=461 T=\"T01 T09\")
make: *** [Makefile:662: land] Error 2
";

/// Batch 461-5 attempt 7's end (`l7r-lane/attempts/461-5-7.log`): the gate green, then the landing's refusal before the ticks.
const TICKS: &str = "gate green (the whole suite and every pool map)
land: refused before the ticks - nothing ticked, nothing pushed: review passes with no ledger row - make ledger-owed WRITE=\"<where you recorded what you did>\"
make: *** [Makefile:662: land] Error 2
";

/// T01's landing refused by the hold wherever its set holds it.
fn held(w: &World) {
    std::fs::write(w.common.join("refuse-T01"), HOLD).unwrap();
}

fn hand_ins(w: &World, tasks: &[&str]) -> Vec<String> {
    tasks
        .iter()
        .map(|t| w.hand_in("461", t, &format!("f/{t}.txt"), &format!("{t}\n")))
        .collect()
}

fn ejects(w: &World) -> Vec<Value> {
    w.lane()
        .into_iter()
        .filter(|x| x["event"] == "eject")
        .collect()
}

fn landed_in(w: &World, sha: &str) -> bool {
    w.lane()
        .iter()
        .any(|x| x["event"] == "landed" && x["landed"].as_array().unwrap().contains(&json!(sha)))
}

fn owed(w: &World) -> Vec<String> {
    w.lane()
        .iter()
        .filter(|x| x["event"] == "owed")
        .map(|x| x["line"].as_str().unwrap().to_owned())
        .collect()
}

fn batches(w: &World) -> Vec<Value> {
    w.lane()
        .into_iter()
        .filter(|x| x["event"] == "batch")
        .map(|x| x["changes"].clone())
        .collect()
}

fn lane_at<'a>(w: &'a World, now: &'a dyn Fn() -> f64) -> Lane<'a> {
    Lane {
        common: &w.common,
        now,
        env: &no_env,
        moved: unmoved(),
    }
}

/// 461 T123: a held change waits with the runner going on - put off by every step, whichever runner, until `origin/main` moves or the
/// recheck is due - so a later hand-in lands without a `make lane-start`, and a recheck held again says nothing new.
#[test]
fn a_hold_leaves_its_change_waiting_the_rest_lands_and_the_runner_goes_on_forming_it_again_only_once_main_moves_or_the_recheck_is_due(
) {
    let w = world("lane-run-hold");
    let shas = hand_ins(&w, &["T01", "T02"]);
    held(&w);
    let l = lane_of(&w);
    assert_eq!(step(&l), Ok(true));
    let said = owed(&w);
    assert_eq!(said.len(), 2, "{said:?}");
    assert!(
        said[1].contains("461 T01 left waiting on a hold"),
        "{said:?}"
    );
    assert!(
        said[1].contains("make land F=461 T=\"T01 T09\""),
        "{said:?}"
    );
    assert!(said[1].contains("the runner goes on"), "{said:?}");
    assert!(ejects(&w).is_empty());
    assert!(repairs::read(&w.common).is_empty());
    assert!(landed_in(&w, &shas[1]));
    assert!(!landed_in(&w, &shas[0]));
    // the runner did not stop, and the batch is ended, not open: the held task's own hand-in is not stuck behind it
    assert!(w.lane().iter().all(|x| x[crate::wake::STOPPED] != true));
    assert!(log::batches(&w.lane()).iter().all(|b| !b.open()));
    let landed = w
        .lane()
        .into_iter()
        .rev()
        .find(|x| x["event"] == "landed")
        .unwrap();
    assert_eq!(landed["hold"]["held"], json!([shas[0]]));
    // the next step, of this runner or the next start's, forms nothing: origin/main has not moved and the recheck is not due
    assert_eq!(step(&l), Ok(false));
    assert_eq!(batches(&w).len(), 1);
    // a later hand-in lands without the held change
    let three = w.hand_in("461", "T03", "f/T03.txt", "T03\n");
    assert_eq!(step(&l), Ok(true));
    assert_eq!(batches(&w)[1], json!([three]));
    assert!(landed_in(&w, &three));
    // origin/main moved: the held change is formed again, held again, and the recheck says nothing new
    let before = owed(&w).len();
    assert_eq!(step(&l), Ok(true));
    assert_eq!(batches(&w)[2], json!([shas[0]]));
    assert_eq!(owed(&w).len(), before, "{:?}", owed(&w));
    assert!(ejects(&w).is_empty());
    // the hold gone, origin/main unmoved: put off until the recheck is due, then T01 lands
    std::fs::remove_file(w.common.join("refuse-T01")).unwrap();
    assert_eq!(step(&l), Ok(false));
    let later = || now() + HOLD_RECHECK_S + 1.0;
    assert_eq!(step(&lane_at(&w, &later)), Ok(true));
    assert!(landed_in(&w, &shas[0]));
    assert!(ejects(&w).is_empty());
}

/// Batch 461-5's r8 (attempt 6): the hold met a halving's half, where a red half is never read again.
#[test]
fn a_hold_met_inside_a_halving_leaves_its_change_waiting_and_the_halving_runs_on_without_it() {
    let w = world("lane-run-hold-halving");
    let tasks = ["T01", "T02", "T03", "T04"];
    let shas = hand_ins(&w, &tasks);
    // the row with no `make land` of its own to name: the stop line names none
    let bare = HOLD.split("; f/T01.txt").next().unwrap();
    std::fs::write(w.common.join("refuse-T01"), format!("{bare}\n")).unwrap();
    // T04's red no change's delta touches: the batch is halved, and its first half meets the hold
    let none = PHASE.replace("lib/two", "lib/none");
    std::fs::write(w.common.join("phase-T04"), format!("{none}\n")).unwrap();
    assert_eq!(step(&lane_of(&w)), Ok(true));
    let said = owed(&w);
    let err = said.last().unwrap();
    assert!(err.contains("461 T01 left waiting on a hold"), "{err}");
    assert!(!err.contains("(make land"), "{err}");
    let out: Vec<Value> = ejects(&w).iter().map(|x| x["change"].clone()).collect();
    assert_eq!(out, [json!(shas[3])]);
    assert!(landed_in(&w, &shas[1]) && landed_in(&w, &shas[2]));
    assert!(!landed_in(&w, &shas[0]));
}

/// Batch 461-5 attempt 7, and the ruling on `ask:lane-T301` (462-9): a refusal before the ticks after a green gate is bookkeeping.
#[test]
fn a_refusal_before_the_ticks_stops_the_runner_with_the_batch_open_nothing_halved_or_ejected() {
    let w = world("lane-run-ticks");
    hand_ins(&w, &["T01", "T02"]);
    std::fs::write(w.common.join("refuse"), TICKS).unwrap();
    let err = step(&lane_of(&w)).unwrap_err();
    assert!(
        err.contains("refused before the ticks at attempt 1"),
        "{err}"
    );
    assert!(err.contains("make ledger-owed WRITE="), "{err}");
    assert_eq!(w.events(), ["batch", "carry", "run", "owed"]);
    assert!(ejects(&w).is_empty());
    assert!(repairs::read(&w.common).is_empty());
    assert!(open(&w).open());
}

/// Batch 462-10 attempt 2 (`l7r-lane/attempts/462-10-2.log`): a first-pass row naming its task, ejected `red` as repair r15 - a
/// refusal is routed to its builder with its own command (`why` `refusal`), never a red, never a pin, however often it comes back.
#[test]
fn a_first_pass_row_naming_a_task_is_routed_as_a_refusal_never_a_red_or_a_pin() {
    let w = world("lane-run-refusal");
    let shas = hand_ins(&w, &["T01", "T02"]);
    let row = "land: refused before anything ran - nothing landed, nothing ticked. Every refusal:
  T02: tick: refused - the round arbiter's tooling fix is open - make it, with its test, in this feature before going on (feature 379):
      made:     make arbiter-fix-done ID=\"<trigger>\" NOTE=\"<what was built>\"
";
    std::fs::write(w.common.join("refuse-T02"), row).unwrap();
    let l = lane_of(&w);
    assert_eq!(step(&l), Ok(true));
    let out = ejects(&w);
    assert_eq!(out.len(), 1);
    assert_eq!(out[0]["change"], json!(shas[1]));
    assert_eq!(out[0]["why"], "refusal");
    let entry = &repairs::read(&w.common)[0];
    assert_eq!(entry["why"], "refusal");
    assert!(entry["units"][0]
        .as_str()
        .unwrap()
        .contains("make arbiter-fix-done"));
    assert!(landed_in(&w, &shas[0]));
    // its repair refused so again, a later batch: ejected again, no pin, no arbiter asked
    w.hand_in("461", "T02", "f/T02-again.txt", "again\n");
    assert_eq!(step(&l), Ok(true));
    let out = ejects(&w);
    assert_eq!(out.len(), 2);
    assert_eq!(out[1]["why"], "refusal");
    assert!(!w.common.join("asked").exists());
}
