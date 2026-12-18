// A LANDING REFUSAL THAT IS NO CHANGE'S RED, end to end (feature 461 T109; T117's halving part; the round arbiter's ruling on
// `ask:lane-T301`): a first-pass HOLD - a started task's mark holding the landing until that task lands - leaves the changes it
// holds waiting, never ejected, whether the set it refuses is the batch's first or a halving's half, and the rest runs; once only
// held changes are left the batch ends and the runner goes on, putting them off until `origin/main` moves or the recheck is due (461 T123). A refusal BEFORE THE PUSH,
// after a green gate, is never halved, ejected or pinned: the ledger row's is run again once on `origin/main` taken anew (461 T117),
// and any other, or the ledger row's met again, stops the runner with the batch open.

use super::*;
use crate::runner::run::snapshot::HOLD_RECHECK_S;

// Batch 461-5 attempt 3's row (`l7r-lane/attempts/461-5-3.log`, 2026-11-28), cut, its tasks and path the world's: T09 the started
// task, T01 the change it holds, `f/T01.txt` the path the old reading placed it by.
const HOLD: &str = "land: refused before anything ran - nothing landed, nothing ticked. Every refusal:
  held by T09 [bugfix] a test that never ends  <- started (make task-start), its edit of f/T01.txt in this push: land it with make land F=461 T=T09 - and T01 cannot land beside it (451 T101): T01 was never started in this clone (make task-start F=461 T=T01); f/T01.txt in the delta holds T09's edit of 2026-11-28T11:49:10.260Z, not theirs - land them together (make land F=461 T=\"T01 T09\")
make: *** [Makefile:662: land] Error 2
";

// Batch 461-5 attempt 7's end (`l7r-lane/attempts/461-5-7.log`): the gate green, then the landing's refusal before the push.
const TICKS: &str = "gate green (the whole suite and every pool map)
land: refused before the push - nothing pushed: review passes with no ledger row - make ledger-owed WRITE=\"<where you recorded what you did>\"
make: *** [Makefile:662: land] Error 2
";

// T01's landing refused by the hold wherever its set holds it.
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
        env: &quiet_env,
        moved: unmoved(),
    }
}

// 461 T123: a held change waits with the runner going on - put off by every step, whichever runner, until `origin/main` moves or the
// recheck is due - so a later hand-in lands without a `make lane-start`, and a recheck held again says nothing new.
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

// 462 T636, lane-65's shape at `origin`: T01's closing tick refused for the feature's report alone is a filing's wait - T01 held,
// not ejected, no repair filed, its line naming the filing's command - and T01 lands once the filing clears the row.
#[test]
fn a_closing_tick_owing_only_the_report_holds_its_change_for_the_filing_never_ejects_it() {
    let w = world("lane-run-hold-filing");
    let shas = hand_ins(&w, &["T01", "T02"]);
    let row = "land: refused before anything ran - nothing landed, nothing ticked. Every refusal:
  T01: tick: refused - this tick would close the feature, and:
      461-x has no report.md - `make feature-report F=461 WRITE=1` writes it (FR-009)
make: *** [Makefile:729: land] Error 2
";
    std::fs::write(w.common.join("refuse-T01"), row).unwrap();
    let l = lane_of(&w);
    assert_eq!(step(&l), Ok(true));
    assert!(ejects(&w).is_empty());
    assert!(repairs::read(&w.common).is_empty());
    assert!(landed_in(&w, &shas[1]));
    let said = owed(&w);
    let line = said.last().unwrap();
    assert!(line.contains("461 T01 left waiting on a hold"), "{said:?}");
    assert!(
        line.contains(
            "once the filing it names reaches main - run (make feature-report F=461 WRITE=1)"
        ),
        "{said:?}"
    );
    std::fs::remove_file(w.common.join("refuse-T01")).unwrap();
    let later = || now() + HOLD_RECHECK_S + 1.0;
    assert_eq!(step(&lane_at(&w, &later)), Ok(true));
    assert!(landed_in(&w, &shas[0]));
    assert!(ejects(&w).is_empty());
}

// Batch 461-5's r8 (attempt 6): the hold met a halving's half, where a red half is never read again.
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
    std::fs::write(w.common.join("phase-T04"), none).unwrap();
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

// A refusal before the push that is the writer's (`land/writers.rs`): one the lane cannot answer itself.
const WRITER: &str = "gate green (the whole suite and every pool map)
land: refused before the push - nothing pushed: uncommitted changes in the clone, not this landing's: dev/x.md - commit them (or let their writer finish), then land
make: *** [Makefile:662: land] Error 2
";

// Batch 461-5 attempt 7 (461 T117): the ledger row's refusal before the push, after a green gate, is the lane's to answer - its
// rows reached main after the carry - so the set is run again ONCE on the tree brought to `origin/main`, carried anew; green, it
// lands, nothing halved, ejected or pinned.
#[test]
fn a_ledger_refusal_before_the_push_takes_main_again_recarries_and_runs_again_once_then_lands() {
    let w = world("lane-run-ticks-again");
    let shas = hand_ins(&w, &["T01", "T02"]);
    std::fs::write(w.common.join("refuse"), TICKS).unwrap();
    std::fs::write(w.common.join("refuse-once"), "").unwrap();
    assert_eq!(step(&lane_of(&w)), Ok(true));
    assert_eq!(
        w.events(),
        ["batch", "carry", "run", "again", "carry", "run", "push", "landed", "owed"]
    );
    let again = w
        .lane()
        .into_iter()
        .find(|x| x["event"] == "again")
        .unwrap();
    assert_eq!(again["why"], "ledger");
    assert_eq!(again["n"], 1);
    assert!(again["line"]
        .as_str()
        .unwrap()
        .contains("make ledger-owed WRITE="));
    assert!(again["attempt"].as_str().unwrap().ends_with("lane-1-1.log"));
    assert!(ejects(&w).is_empty());
    assert!(repairs::read(&w.common).is_empty());
    assert!(landed_in(&w, &shas[0]) && landed_in(&w, &shas[1]));
}

// The ledger row's refusal met again on the run it was given: the runner stops with the batch open, as for any refusal before the
// push, saying it already ran again - and a resume that meets it once more runs no third time.
#[test]
fn a_ledger_refusal_met_again_after_its_one_rerun_stops_the_runner_with_the_batch_open() {
    let w = world("lane-run-ticks");
    hand_ins(&w, &["T01", "T02"]);
    std::fs::write(w.common.join("refuse"), TICKS).unwrap();
    let err = step(&lane_of(&w)).unwrap_err();
    assert!(
        err.contains("refused before the push at attempt 2"),
        "{err}"
    );
    assert!(err.contains("already run again once"), "{err}");
    assert!(err.contains("make ledger-owed WRITE="), "{err}");
    assert_eq!(
        w.events(),
        ["batch", "carry", "run", "again", "carry", "run", "owed"]
    );
    assert!(ejects(&w).is_empty());
    assert!(repairs::read(&w.common).is_empty());
    assert!(open(&w).open());
    let b = open(&w);
    let remaining: Vec<String> = b.changes.clone();
    let err = resume(&lane_of(&w), &b, &remaining).unwrap_err();
    assert!(err.contains("at attempt 3"), "{err}");
    assert_eq!(w.events().iter().filter(|e| *e == "again").count(), 1);
}

// A refusal before the push the lane cannot answer (the writer's): the runner stops at once, the batch open, nothing run again,
// halved or ejected (461 T109, the ruling on `ask:lane-T301`).
#[test]
fn a_refusal_before_the_push_the_lane_cannot_answer_stops_the_runner_with_the_batch_open() {
    let w = world("lane-run-ticks-writer");
    hand_ins(&w, &["T01", "T02"]);
    std::fs::write(w.common.join("refuse"), WRITER).unwrap();
    let err = step(&lane_of(&w)).unwrap_err();
    assert!(
        err.contains("refused before the push at attempt 1"),
        "{err}"
    );
    assert!(!err.contains("already run again"), "{err}");
    assert!(err.contains("uncommitted changes in the clone"), "{err}");
    assert_eq!(w.events(), ["batch", "carry", "run", "owed"]);
    assert!(ejects(&w).is_empty());
    assert!(repairs::read(&w.common).is_empty());
    assert!(open(&w).open());
}

// Batch 462-10 attempt 2 (`l7r-lane/attempts/462-10-2.log`): a first-pass row naming its task, ejected `red` as repair r15 - a
// refusal is routed to its builder with its own command (`why` `refusal`), never a red, never a pin, however often it comes back. Its
// row owes the open tooling fix AND more (468 T164: the fix alone is an ordering wait, `snapshot/held_out.rs`).
#[test]
fn a_first_pass_row_naming_a_task_is_routed_as_a_refusal_never_a_red_or_a_pin() {
    let w = world("lane-run-refusal");
    let shas = hand_ins(&w, &["T01", "T02"]);
    let row = "land: refused before anything ran - nothing landed, nothing ticked. Every refusal:
  T02: tick: refused - 
      (1) T02 is not started in this clone (make task-start F=461 T=T02)
      (2) the round arbiter's tooling fix is open - make it, with its test, in this feature before going on (feature 379):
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

// 463 T051, the develop branch layout: the hold's `main` is `origin/main` as the coordinator's tree, a linked
// worktree, reads it, so the held change is put off while it stands and formed again once it moves - today's behavior.
#[test]
fn in_the_new_layout_a_held_change_is_put_off_against_origin_main_read_in_the_coordinator_s_tree() {
    let w = world("lane-run-hold-layout");
    let coordinator = w.clone.clone();
    let shas = hand_ins(&w, &["T01", "T02"]);
    held(&w);
    let l = lane_of(&w);
    assert_eq!(step(&l), Ok(true));
    assert!(landed_in(&w, &shas[1]));
    let landed = w
        .lane()
        .into_iter()
        .rev()
        .find(|x| x["event"] == "landed")
        .unwrap();
    assert_eq!(landed["hold"]["held"], json!([shas[0]]));
    let main = git(&coordinator, &["rev-parse", "origin/main"]);
    assert_eq!(landed["hold"]["main"], json!(main.trim()));
    assert_eq!(step(&l), Ok(false));
    assert_eq!(batches(&w).len(), 1);
    let three = w.hand_in("461", "T03", "f/T03.txt", "T03\n");
    assert_eq!(step(&l), Ok(true));
    assert_eq!(batches(&w)[1], json!([three]));
    assert_eq!(step(&l), Ok(true));
    assert_eq!(batches(&w)[2], json!([shas[0]]));
}

// Batch lane-216 attempt 1's end (`l7r-lane/attempts/lane-216-1.log`, 2026-12-05), cut: every gate it named green, then `make land`'s
// own re-check of the green-gate stamp refused (`land/long_runs.rs`).
const STAMP: &str = "hooks-test: 0 guard suites green, 39 unchanged since they last went green (35 kept across a fix-up, not run on the fixed code; no hooks stamp written)
land: the gates it named are green, but the green-gate stamp still refuses - nothing landed:
gate-stamp: refusing to push code that no green gate has seen (constitution Principle XIII):
  hooks: the last green gate ran against DIFFERENT code than you are pushing (make hooks-test again)
gate-stamp: run the named gate at the repository root and push again - it stamps on success.
gate-stamp: escape hatch, with a reason: GATE_STAMP_OK='<why this push is safe>'

make: *** [Makefile:786: land] Error 1
";

// 468 T218, batch lane-216 attempt 1 (code 2, `red` []): the stamp's refusal after green gates is the lane's own red - named on the
// `run` line by its stale area, the runner stopped with the batch open, nothing halved or ejected - where it was read as a red the
// record does not hold, halved, and 068f7e80e9 ejected as r259 under `red in  on 468 T210`.
#[test]
fn a_stamp_refusal_after_green_gates_is_the_lane_s_own_red_and_stops_the_runner_with_the_batch_open(
) {
    let w = world("lane-run-stamp");
    hand_ins(&w, &["T01", "T02"]);
    std::fs::write(w.common.join("refuse"), STAMP).unwrap();
    let err = step(&lane_of(&w)).unwrap_err();
    assert!(
        err.contains("the green-gate stamp still refused at attempt 1"),
        "{err}"
    );
    assert!(err.contains("the lane's own red"), "{err}");
    assert!(
        err.contains("hooks: the last green gate ran against DIFFERENT code"),
        "{err}"
    );
    assert_eq!(w.events(), ["batch", "carry", "run", "owed"]);
    let run = w.lane().into_iter().find(|x| x["event"] == "run").unwrap();
    assert_eq!(run["red"], json!(["land-stamp hooks: the last green gate ran against DIFFERENT code than you are pushing (make hooks-test again)"]));
    assert!(ejects(&w).is_empty());
    assert!(repairs::read(&w.common).is_empty());
    assert!(open(&w).open());
}

// Batch lane-348 attempt 1's end (`l7r-lane/attempts/lane-348-1.log`, 2026-12-08), cut: every gate green, then the landing's wait
// for the claims round ran out (`land`'s `claims_wait.rs`, `claims_stop_line`).
const CLAIMS: &str = "hooks-test: 0 guard suites green, 38 unchanged since they last went green
land: waiting for the claims round before the push - uncommitted changes: M docs/guidance/maps/building-programs/part-2.md
land: the gates are green, but the claims round did not finish in 20 min - nothing landed: uncommitted changes: M docs/guidance/maps/building-programs/part-2.md
make: *** [Makefile:822: land] Error 2
";

// 477 T239, batch lane-348 attempt 1 (code 2, `red` []): the claims round's stop after green gates is said as such - its line,
// what it owes and the session's commands - the runner stopped with the batch open, nothing halved, bisected or ejected, where it
// was read as `red in ` and bisected to 250701bec0 as "a flaky red?".
#[test]
fn a_claims_round_stop_after_green_gates_is_said_as_such_and_never_bisected() {
    let w = world("lane-run-claims");
    hand_ins(&w, &["T01", "T02"]);
    std::fs::write(w.common.join("refuse"), CLAIMS).unwrap();
    let err = step(&lane_of(&w)).unwrap_err();
    assert!(
        err.contains("the claims round did not finish in 20 min"),
        "{err}"
    );
    assert!(
        err.contains("M docs/guidance/maps/building-programs/part-2.md"),
        "{err}"
    );
    assert!(err.contains("make claims-owed"), "{err}");
    assert!(err.contains("make lane-start resumes"), "{err}");
    assert!(err.contains("nothing halved, bisected or ejected"), "{err}");
    assert_eq!(w.events(), ["batch", "carry", "run", "owed"]);
    assert!(ejects(&w).is_empty());
    assert!(repairs::read(&w.common).is_empty());
    assert!(open(&w).open());
}

// The same writer's refusal in the words a landing built before 486 T21 prints (`refused before the ticks`): the runner and the
// `make land` it runs are two builds, so a landing's old words still stop the runner with the batch open - never read as a red.
#[test]
fn a_landing_s_old_words_for_a_refusal_before_the_push_still_stop_the_runner() {
    let w = world("lane-run-ticks-old");
    hand_ins(&w, &["T01", "T02"]);
    let old = WRITER.replace(
        "before the push - nothing pushed",
        "before the ticks - nothing ticked, nothing pushed",
    );
    std::fs::write(w.common.join("refuse"), old).unwrap();
    let err = step(&lane_of(&w)).unwrap_err();
    assert!(
        err.contains("refused before the push at attempt 1"),
        "{err}"
    );
    assert!(err.contains("before the ticks - nothing ticked"), "{err}");
    assert_eq!(w.events(), ["batch", "carry", "run", "owed"]);
    assert!(ejects(&w).is_empty());
    assert!(open(&w).open());
}
