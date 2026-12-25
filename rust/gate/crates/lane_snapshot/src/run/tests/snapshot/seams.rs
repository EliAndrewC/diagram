// The snapshot batch's seams on a real repository: the rules are tested on descriptions and bare directories beside their modules
// (`snapshot/` here, `unowned/` and `spec_taken/` in `rust/gate/crates/lane_batch/src/run/`); here each reader and actor between
// them runs once on git and the stand-in `make`, one case a road.

use super::super::super::snapshot::ALONE;
use super::*;
use l7r_gate_lane_base::lines::REVIEW_ONLY;
use l7r_gate_lane_batch::run::spec_taken::TOOK;
use l7r_gate_lane_batch::run::unowned::develop::{REFORMED, WAIT};
use l7r_gate_lane_batch::run::unowned::EVENT;

// The tracked file whose text the stand-in landing's refusal is, while the tree holds it (`world.rs`'s `RED_LINES`).
const PART: &str = "specs/461-x/archive/refuse.md";

// A row on [`PART`], a file the session filed, as a first pass prints it.
const TAKEN: &str = "push-checks: /specs/461-x/archive/refuse.md:3: task id T01 is taken (030-T01-T01.md:3) - file a task with `make task-add F=<n> TITLE=...`, which takes the next free id";

// A record gate's row: it names no change and no file of the batch.
const PATHLESS: &str = "entry-gate.sh: RECORD GATE: the delta owes record checks that have no answer at the content being pushed. | record-owed: 4 unit(s) owed";

// A row naming a file of T01's change.
const BESIDE: &str = "push-checks: sync-with-main: a process ident's directory is incomplete (above) - it said: check-process-idents: a.txt:25: the setting WHOLE cites no process decision";

// The world whose develop holds [`PART`], the first pass refused on `rows`, and T01's change above it.
fn refusing(tag: &str, rows: &[&str]) -> (World, String) {
    let w = world(tag);
    w.staged();
    w.filing(
        PART,
        &l7r_gate_lane_batch::run::bare::row(&rows.join("\n  ")),
    );
    let one = w.on_develop("T01", "a.txt", "a\n");
    (w, one)
}

fn lines_of(w: &World, event: &str) -> Vec<Value> {
    let own = |x: &Value| x["event"] == event;
    w.lane().into_iter().filter(own).collect()
}

fn last_landed(w: &World) -> Value {
    lines_of(w, "landed").pop().unwrap()
}

// `staging` dropped the part after the snapshot was cut - taken from it, the attempt run again, and the batch lands.
#[test]
fn a_spec_row_staging_has_fixed_is_taken_from_it_and_the_batch_lands() {
    let (w, one) = refusing("lane-seam-spec-taken", &[TAKEN]);
    let develop = git(&w.clone, &["rev-parse", "refs/heads/develop"]);
    let fixed = w.removed_on_develop(PART);
    git(&w.clone, &["update-ref", "refs/heads/develop", &develop]);
    assert_eq!(step(&lane_of(&w)), Ok(true), "{:?}", w.lane());
    let took = &lines_of(&w, TOOK)[0];
    assert_eq!(
        (&took["paths"], &took["staging"]),
        (&json!([PART]), &json!(fixed))
    );
    assert_eq!(lines_of(&w, "run").len(), 2);
    assert_eq!(last_landed(&w)["landed"], json!([one]));
}

// The batch ends on the filed part, and no batch forms again on its snapshot, nor on a later tip of `develop` that refuses the row
// still, since each would end on the same bad line. Each tip is asked once by the first pass alone; the tip that answers it lands
// both changes.
// Asserts FOREIGN_RED_EJECTS_NOTHING.named_file_ends_batch.
// Asserts FOREIGN_RED_EJECTS_NOTHING.tip_asked_before_batch.
#[test]
fn a_row_on_a_filed_part_ends_the_batch_once_and_no_batch_forms_till_develop_answers_it() {
    let (w, one) = refusing("lane-seam-unowned", &[TAKEN]);
    let l = lane_of(&w);
    let first_passes = || {
        let text = std::fs::read_to_string(w.common.join("first-passes"));
        text.unwrap_or_default().lines().count()
    };
    assert_eq!(step(&l), Ok(true));
    assert_eq!(w.owed().len(), 1, "{:?}", w.owed());
    assert_eq!(step(&l), Ok(false));
    let why = w.lane().pop().unwrap()["why"].to_string();
    assert!(why.contains("a first-pass row on files no change"), "{why}");
    let two = w.on_develop("T02", "b.txt", "b\n");
    assert_eq!(step(&l), Ok(false), "{:?}", w.lane());
    assert_eq!(step(&l), Ok(false));
    assert_eq!((lines_of(&w, "batch").len(), first_passes()), (1, 1));
    assert_eq!(w.owed().len(), 1, "{:?}", w.owed());
    let why = lines_of(&w, "declines").pop().unwrap()["why"].to_string();
    assert!(why.contains("batch lane-1"), "{why}");
    assert!(why.contains("task id T01 is taken"), "{why}");
    w.removed_on_develop(PART);
    assert_eq!(step(&l), Ok(true));
    assert_eq!(first_passes(), 2);
    assert_eq!(last_landed(&w)["landed"], json!([one, two]));
    assert!(lines_of(&w, "eject").is_empty());
}

// An end that names no check is asked nothing, so a batch forms on the next tip; refused on the same files, it ends on its `landed`
// line alone, the session told once.
// Asserts FOREIGN_RED_EJECTS_NOTHING.named_file_ends_batch.
#[test]
fn a_batch_the_same_files_refuse_again_ends_saying_nothing_new() {
    let (w, _one) = refusing("lane-seam-again", &[TAKEN]);
    let l = lane_of(&w);
    assert_eq!(step(&l), Ok(true));
    let mut end = lines_of(&w, EVENT).pop().unwrap();
    end["checks"] = json!([]);
    l.append(EVENT, &end).unwrap();
    w.on_develop("T02", "b.txt", "b\n");
    assert_eq!(step(&l), Ok(true), "{:?}", w.lane());
    assert_eq!(lines_of(&w, "batch").len(), 2);
    let landed = last_landed(&w);
    assert_eq!(
        (&landed["batch"], &landed["landed"]),
        (&json!("lane-2"), &json!([]))
    );
    assert_eq!(w.owed().len(), 1, "{:?}", w.owed());
    assert!(lines_of(&w, "eject").is_empty());
}

// A failing line in a file two changes wrote blames the one that wrote it last alone, and the other lands.
#[test]
fn a_failing_line_blames_the_change_that_last_wrote_its_file() {
    let w = world("lane-seam-last-wrote");
    w.staged();
    w.on_develop("T01", "f/a.md", "1\n");
    let two = w.on_develop("T02", "f/a.md", "1\n2\n");
    let text = l7r_gate_lane_batch::run::bare::row("push-checks: f/a.md:2: found wrong");
    std::fs::write(w.common.join("refuse-T02"), text).unwrap();
    let _ = step(&lane_of(&w));
    let ejected: Vec<Value> = lines_of(&w, "eject")
        .iter()
        .map(|x| x["change"].clone())
        .collect();
    assert_eq!(ejected, [json!(two)], "{:?}", w.lane());
}

// ... and one in a file a filing wrote after the change blames no change: the batch ends naming the filing, nothing ejected.
// Asserts FOREIGN_RED_EJECTS_NOTHING.foreign_row_ejects_nothing.
#[test]
fn a_failing_line_in_a_file_a_filing_wrote_last_blames_no_change() {
    let w = world("lane-seam-filing-wrote");
    w.staged();
    w.on_develop("T01", "f/a.md", "1\n");
    let filing = w.filing("f/a.md", "1\n2\n");
    let text = l7r_gate_lane_batch::run::bare::row("push-checks: f/a.md:2: found wrong");
    std::fs::write(w.common.join("refuse"), text).unwrap();
    assert_eq!(step(&lane_of(&w)), Ok(true), "{:?}", w.lane());
    assert!(lines_of(&w, "eject").is_empty(), "{:?}", w.lane());
    let owners = lines_of(&w, "unowned")[0]["owners"].to_string();
    assert!(owners.contains(&filing[..10]), "{owners}");
}

// The stop names the change a row beside it names; `develop` moved past the snapshot, the resume ends the batch to re-form on the
// tip with no attempt run.
// Asserts FOREIGN_RED_EJECTS_NOTHING.stale_snapshot_reforms.
#[test]
fn a_stop_on_a_stale_snapshot_names_the_change_beside_and_its_resume_ends_the_batch() {
    let (w, one) = refusing("lane-seam-stale", &[PATHLESS, BESIDE]);
    let l = lane_of(&w);
    let stop = step(&l).unwrap_err();
    let said = format!(" names the batch's {} (461 T01)", &one[..10]);
    assert!(stop.contains(&said), "{stop}");
    let two = w.on_develop("T02", "b.txt", "b\n");
    assert_eq!(resume(&l, &open(&w), std::slice::from_ref(&one)), Ok(()));
    assert_eq!(lines_of(&w, REFORMED)[0]["develop"], json!(two));
    assert_eq!(lines_of(&w, "run").len(), 1);
    assert_eq!(last_landed(&w)["landed"], json!([]));
    assert!(log::batches(&w.lane()).iter().all(|b| !b.open()));
}

// The batch waits on `develop`, whose tip is asked the row once by the first pass alone and answers it: the batch re-forms there
// and lands.
// Asserts FOREIGN_RED_EJECTS_NOTHING.no_file_waits_on_develop.
#[test]
fn a_pathless_row_develop_answers_re_forms_the_batch_on_its_tip_which_lands_it() {
    let (w, one) = refusing("lane-seam-develop", &[PATHLESS]);
    let l = lane_of(&w);
    let stop = step(&l).unwrap_err();
    assert!(stop.contains("waits for develop to move past its snapshot"));
    let set = std::slice::from_ref(&one);
    let first_passes = || {
        let text = std::fs::read_to_string(w.common.join("first-passes"));
        text.unwrap_or_default().lines().count()
    };
    resume(&l, &open(&w), set).unwrap();
    assert_eq!((first_passes(), lines_of(&w, WAIT).len()), (0, 1));
    let answer = w.removed_on_develop(PART);
    resume(&l, &open(&w), set).unwrap();
    assert_eq!(first_passes(), 1);
    assert_eq!(lines_of(&w, REFORMED)[0]["develop"], json!(answer));
    assert_eq!(step(&l), Ok(true));
    let landed = last_landed(&w);
    assert_eq!(
        (&landed["batch"], &landed["landed"]),
        (&json!("lane-2"), &json!([one]))
    );
}

// Both changes' ticks wait on a fix pending on a task outside the batch - held out with no first pass asked.
#[test]
fn changes_whose_ticks_wait_on_a_fix_pending_elsewhere_are_held_before_the_gate() {
    let w = world("lane-seam-pending");
    w.staged();
    let ruling = json!({"trigger": "ask:x", "fix": "open", "tooling_fix": "the fix"});
    let row = json!({"fix_of": "ask:x", "status": "pending", "note": "n", "test": "t", "task": "462 T01"});
    w.filing("specs/461-x/arbiter.jsonl", &format!("{ruling}\n{row}\n"));
    let one = w.on_develop("T01", "f/T01.txt", "1\n");
    let two = w.on_develop("T02", "f/T02.txt", "2\n");
    assert_eq!(step(&lane_of(&w)), Ok(true), "{:?}", w.lane());
    assert!(lines_of(&w, "run").is_empty() && lines_of(&w, "eject").is_empty());
    let hold = &last_landed(&w)["hold"];
    assert_eq!(hold["held"], json!([one, two]));
    let rows = hold["rows"].to_string();
    assert!(rows.contains("ask:x") && rows.contains("462 T01"), "{rows}");
}

// Develop's engine code with no hand-in is a batch of its own whose tier review is asked once; a run of it taken again while that
// is owed writes nothing.
#[test]
fn engine_code_alone_owes_its_tier_review_and_a_run_taken_again_waits_for_it() {
    let w = world("lane-seam-alone");
    w.reviewed();
    let code = w.filing("rust/x/src/lib.rs", "pub fn x() {}\n");
    let l = lane_of(&w);
    assert_eq!(step(&l), Ok(true), "{:?}", w.lane());
    assert_eq!(w.events(), ["batch", "owed"], "{:?}", w.lane());
    let b = open(&w);
    assert_eq!(b.lines[0][ALONE], true);
    assert_eq!(b.lines[0][REVIEW_ONLY], json!([code]));
    assert!(w.owed()[0].contains("tier review is owed"));
    assert_eq!(super::super::super::snapshot::again(&l, &b, &[]), Ok(()));
    assert_eq!(w.events(), ["batch", "owed"], "{:?}", w.lane());
}

// A runner whose tree's tool moved forms no batch of filings, nor one of develop's own code.
#[test]
fn a_runner_whose_tree_s_tool_moved_forms_no_filings_batch_and_none_alone() {
    let moved_tool = r#"{"commit": "bbbbbbbbbbbb2222", "dirty": {}}"#;
    let w = super::super::outrun::stamped("lane-seam-outrun", moved_tool);
    w.staged();
    let moved = std::cell::RefCell::new(None);
    let l = Lane {
        common: &w.common,
        now: &now,
        env: &super::super::outrun::old,
        moved: &moved,
    };
    let filed = w.filing("specs/461-x/plan.md", "# plan\n");
    w.tier_moved(&filed, &filed, false);
    assert_eq!(step(&l), Ok(false));
    assert!(moved.take().is_some(), "{:?}", w.lane());
    w.filing("rust/x/src/lib.rs", "pub fn x() {}\n");
    assert_eq!(step(&l), Ok(false));
    assert!(moved.take().is_some(), "{:?}", w.lane());
    assert!(lines_of(&w, "batch").is_empty(), "{:?}", w.lane());
}

// A first-pass row naming a change's task ejects that change, its record file named in the row kept as the red's, and the rest of
// the batch lands.
#[test]
fn a_first_pass_refusal_ejects_the_change_it_names_and_the_rest_lands() {
    const NOTES: &str = "specs/461-x/notes.md";
    let w = world("lane-seam-refusal");
    w.staged();
    let one = w.on_develop("T01", "a.txt", "a\n");
    let two = w.on_develop_all("T02", &[("b.txt", "b\n"), (NOTES, "n\n")]);
    let row = format!("T02: owes its claims round ({NOTES})");
    let said = l7r_gate_lane_batch::run::bare::row(&row);
    std::fs::write(w.common.join("refuse-T02"), said).unwrap();
    assert_eq!(step(&lane_of(&w)), Ok(true), "{:?}", w.lane());
    let gone = lines_of(&w, "eject");
    assert_eq!(gone.len(), 1);
    assert_eq!(
        (&gone[0]["change"], &gone[0]["why"]),
        (&json!(two), &json!("refusal"))
    );
    assert_eq!(last_landed(&w)["landed"], json!([one]));
    assert_eq!(w.origin_holds("a.txt"), "a");
}

// A whole set's red at md-size, as `make done`'s preflight printed it.
const DEAD_ROWS: &str = "md-size: docs/settings/md-size-baseline.jsonl names specs/476-a/plan-done.md, no file - a moved file's row takes its new path, a removed file's row goes.
md-size: docs/settings/md-size-baseline.jsonl names specs/476-a/tasks-done.md, no file - a moved file's row takes its new path, a removed file's row goes.
make[3]: *** [Makefile:1671: _quick] Error 1
preflight: `make quick` failed - the gate stops here (feature 375 FR-004)
GATE FAILED: preflight (fix it and re-run; nothing expensive has run)
";

// The whole set red on the snapshot's own rows, a preflight red that names no unit. With `develop` at the snapshot it is not
// bisected, since a red that names no unit points at no change: one repair on the whole candidate ends the batch, and no snapshot
// batch forms until that repair is on `develop`, though `develop` moves. A batch frozen at a snapshot `develop` is past as its
// whole set turns red ends before any repair, to re-form there. T01 rewrites another row of the baseline, so it wrote neither.
// Asserts FOREIGN_RED_EJECTS_NOTHING.whole_red_reforms.
#[test]
fn a_whole_set_red_on_the_snapshot_s_own_rows_ends_the_batch_once_develop_is_past_it() {
    let w = world("lane-seam-foreign");
    w.staged();
    let one = w.on_develop("T01", "docs/settings/md-size-baseline.jsonl", "b.md\n");
    w.filing(PART, DEAD_ROWS);
    let two = w.on_develop("T02", "b.txt", "b\n");
    let l = lane_of(&w);
    assert_eq!(step(&l), Ok(true), "{:?}", w.lane());
    let runs = lines_of(&w, "run").len();
    assert_eq!(runs, 1, "{:?}", w.lane());
    let said = w.owed().pop().unwrap();
    assert!(said.contains("red in preflight md-size"), "{said}");
    assert!(said.contains("not bisected (499 T34)"), "{said}");
    let entry = &l7r_gate_lane_base::repairs::read(&w.common)[0];
    assert_eq!(
        (&entry["why"], &entry["batch"]),
        (&json!("develop"), &json!("whole-lane-1"))
    );
    assert_eq!(lines_of(&w, "whole").len(), 1);
    assert!(lines_of(&w, "eject").is_empty());
    // the repair open: no snapshot batch forms, `develop` moved or not
    let three = w.on_develop("T03", "c.txt", "c\n");
    step(&l).unwrap();
    assert_eq!(log::batches(&w.lane()).len(), 1, "{:?}", w.lane());
    // the next batch, frozen at T03, its whole set's red read with `develop` past it
    let all = [one, two, three.clone()];
    let fields = json!({"batch": "lane-2", "mode": l7r_gate_lane_base::lines::MODE, "snapshot": three, "changes": all});
    log::append(&w.common, "2026-12-20T00:00:00Z", "batch", &fields).unwrap();
    w.removed_on_develop(PART);
    assert_eq!(resume(&l, &open(&w), &all), Ok(()));
    assert_eq!(lines_of(&w, "run").len(), runs + 1, "{:?}", w.lane());
    // re-formed on its red, the batch before it ended by its repair, not re-formed
    let last = lines_of(&w, REFORMED).pop().unwrap();
    assert_eq!(
        (&last["red"], &last["again"]),
        (&json!(true), &json!(false))
    );
    let said = w.owed().pop().unwrap();
    assert!(
        said.contains("on content no change of the batch wrote (preflight md-size"),
        "{said}"
    );
    assert!(lines_of(&w, "eject").is_empty());
    // a snapshot batch formed since the repair's end: it holds the step no more, and the re-formed batch lands
    assert_eq!(step(&l), Ok(true));
    assert_eq!(last_landed(&w)["landed"], json!(all));
}

// A staged lane whose repository has no `develop` runs no batch over a hand-in waiting, and says why.
#[test]
fn a_lane_with_no_develop_tip_runs_no_batch_and_says_so() {
    let w = world("lane-seam-no-develop");
    w.staged();
    w.on_develop("T01", "a.txt", "a\n");
    git(&w.clone, &["update-ref", "-d", "refs/heads/develop"]);
    assert_eq!(step(&lane_of(&w)), Ok(false), "{:?}", w.lane());
    let said = l7r_gate_lane_batch::run::declines::status_line(&w.lane());
    assert!(said.contains("develop has no tip to snapshot"), "{said}");
}
