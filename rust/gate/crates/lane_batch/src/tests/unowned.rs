// The unowned row's roads over a repository held in memory: a snapshot batch refused on what no change of it wrote, one case a road. What each
// road decides is tested on values beside its module (`run/unowned/`, `run/spec_taken/`); here its readers and actors run between
// the step and the resume, on the git in memory and [`super::ground`]'s `make`. They stand in this crate alone, whose lines they drive, not in the step's
// (`karo_gate_lane_snapshot`), whose own tests take the rest.

use karo_gate_core::ci::fixtures::{commit, git, held_repo as repo};
use karo_gate_lane_base::attribute;
use karo_gate_lane_base::log;
use karo_gate_lane_base::place::Place;
use karo_gate_lane_batch::run::bare::{lane, row};
use karo_gate_lane_batch::run::spec_taken::TOOK;
use karo_gate_lane_batch::run::unowned;
use karo_gate_lane_batch::run::unowned::develop::{REFORMED, WAIT};
use serde_json::{json, Value};

use super::tests::world::world;
use super::tests::{lane_of, open, World};
use super::{resume, step};

// The tracked file whose text the stand-in landing's refusal is, while the tree holds it (`RED_LINES` of
// `lane_snapshot/src/run/tests/world.rs`).
pub(super) const PART: &str = "specs/open/features/461-x/archive/refuse.md";

// A row on [`PART`], a file the session filed, as a first pass prints it.
const TAKEN: &str = "push-checks: /specs/open/features/461-x/archive/refuse.md:3: task id T01 is taken (030-T01-T01.md:3) - file a task with `make task-add F=<n> KIND=<kind>/<domain> TITLE=...`, which takes the next free id";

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
        &karo_gate_lane_batch::run::bare::row(&rows.join("\n  ")),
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

// A whole set's red at md-size, as `make done`'s preflight printed it.
const DEAD_ROWS: &str = "md-size: rust/gate/crates/checks/md-size-baseline.jsonl names specs/open/features/476-a/plan-done.md, no file - a moved file's row takes its new path, a removed file's row goes.
md-size: rust/gate/crates/checks/md-size-baseline.jsonl names specs/open/features/476-a/tasks-done.md, no file - a moved file's row takes its new path, a removed file's row goes.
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
    let one = w.on_develop(
        "T01",
        "rust/gate/crates/checks/md-size-baseline.jsonl",
        "b.md\n",
    );
    w.filing(PART, DEAD_ROWS);
    let two = w.on_develop("T02", "b.txt", "b\n");
    let l = lane_of(&w);
    assert_eq!(step(&l), Ok(true), "{:?}", w.lane());
    let runs = lines_of(&w, "run").len();
    assert_eq!(runs, 1, "{:?}", w.lane());
    let said = w.owed().pop().unwrap();
    assert!(said.contains("red in preflight md-size"), "{said}");
    assert!(said.contains("not bisected (499 T34)"), "{said}");
    let entry = &karo_gate_lane_base::repairs::read(&w.common)[0];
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
    let fields = json!({"batch": "lane-2", "mode": karo_gate_lane_base::lines::MODE, "snapshot": three, "changes": all});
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

// Would catch a change picked onto a candidate formed again, its sha in no line of the batch, named as the session's filing: the
// file's owner is the filing under it. And such a copy that alone wrote the file named by its own sha, which the session cannot look up in
// the batch's line, or the file said to be the feature's.
// Asserts FOREIGN_RED_EJECTS_NOTHING.named_file_ends_batch.
#[test]
fn a_copy_of_the_batch_s_change_is_read_as_the_change_it_copies() {
    let dir = repo("lane-seam-copy");
    let p = dir.path();
    git(p, &["update-ref", "refs/remotes/origin/main", "HEAD"]);
    commit(p, PART, "filed\n");
    let filing = git(p, &["rev-parse", "HEAD"]);
    commit(p, PART, "changed\n");
    git(p, &["commit", "-q", "--amend", "-m", "461 T01: one"]);
    let change = git(p, &["rev-parse", "HEAD"]);
    git(p, &["checkout", "-q", "--detach", &filing]);
    commit(p, "a.txt", "beside\n");
    git(p, &["cherry-pick", &change]);
    assert_ne!(git(p, &["rev-parse", "HEAD"]), change);
    let common = p.join(".git");
    let l = lane(&common);
    let fields = json!({"batch": "lane-1", "changes": [change]});
    l.append("batch", &fields).unwrap();
    let text = row(TAKEN);
    let reds = attribute::reds(&[], ("", ""), &Place::read(p, &[]), &text);
    let units: Vec<String> = reds.into_iter().map(|r| r.unit).collect();
    let stop = || {
        let out = unowned::read(&l, ("lane-1", p), (1, false), &units, (&text, "at"));
        out.err().unwrap()
    };
    let only = format!(
        "the batch's own change {} (\"461 T01: one\"): {PART}",
        &change[..10]
    );
    let stopped = stop();
    let owner = format!("the session's filing {} (", &filing[..10]);
    assert!(stopped.contains(&owner), "{stopped}");
    assert!(!stopped.contains("461 T01: one"), "{stopped}");
    // the filing is on main: the copy alone wrote the file past it
    git(p, &["update-ref", "refs/remotes/origin/main", &filing]);
    let stopped = stop();
    assert!(stopped.contains(&only), "{stopped}");
}
