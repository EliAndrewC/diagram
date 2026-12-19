// A DEVELOP AHEAD OF MAIN WITH NO HAND-IN LANDS ALONE (464 T163): engine code or an integrate repair on `develop` with no hand-in
// beside it formed no batch before - held and re-said hourly (464 T162) for the next hand-in's batch, which may not come. It is now
// a batch of its own: develop's own commits bundled for the tier review (FR-012: "`main` moves only on a green batch, the review
// included"), the candidate gated by `make done`, and main fast-forwarded to it; a red review or gate files ONE `integrate`
// repair and holds that tip, said again each `HOLD_WAIT_S`, until develop moves.

use super::*;
use crate::lines::{MODE, REVIEW_ONLY};
use crate::review::cli as review_cli;
use crate::run::snapshot::{ALONE, HOLD_WAIT_S};

// The gate's stand-in: `make done` red with a `gate-red` file in the common directory, else saying what it ran under.
const DONE: &str = "done:\n\t@c=$$(git rev-parse --git-common-dir); if [ -f \"$$c/gate-red\" ]; then echo 'gate: red'; exit 1; fi; echo \"done spec=$$SPECIFY_FEATURE batch=$$L7R_LANE_BATCH\"\n";

// A world whose clone's Makefile has the gate's stand-in, at the staged setting - `review-tier` `builder` where not `reviewed`.
fn alone_world(tag: &str, reviewed: bool) -> World {
    alone_world_with(tag, reviewed, "")
}

// [`alone_world`] whose gate runs the recipe lines `before` ahead of its stand-in.
fn alone_world_with(tag: &str, reviewed: bool, before: &str) -> World {
    let w = world(tag);
    let makefile = std::fs::read_to_string(w.clone.join("Makefile")).unwrap();
    let done = DONE.replacen("done:\n", &format!("done:\n{before}"), 1);
    put(&w.clone, "Makefile", &format!("{makefile}{done}"));
    put(&w.clone, "specs/464-z/tasks.md", "- [ ] T01 one\n");
    git(&w.clone, &["add", "-A"]);
    git(&w.clone, &["commit", "-qm", "the gate's stand-in"]);
    git(&w.clone, &["push", "-q", "origin", "main"]);
    git(&w.clone, &["fetch", "-q", "origin"]);
    if reviewed {
        w.reviewed();
    } else {
        w.staged();
    }
    w
}

// The pool log's `done` line of an integrate repair's hand-in of `sha` (no `handed_in`, `base` `staged`, `repair_of`).
fn integrated(w: &World, sha: &str) {
    let line = json!({"utc": "2026-11-29T00:00:01Z", "event": "done", "base": "staged", "repair_of": "r1", "detail": "461 T01", "commit": sha});
    let log = w.common.join(l7r_base::names::POOL_LOG);
    let mut text = std::fs::read_to_string(&log).unwrap_or_default();
    let _ = writeln!(text, "{line}");
    std::fs::write(&log, text).unwrap();
}

// The reviewer's `reply` recorded for batch `id`.
fn record(w: &World, id: &str, reply: &str) {
    let file = w.dir.path().join(format!("reply-{id}.md"));
    std::fs::write(&file, reply).unwrap();
    let said = review_cli(
        &["record", id, &file.to_string_lossy()],
        &w.common,
        &w.clone,
        "2026-11-29T03:00:00Z",
    );
    assert_eq!(said.code, 0, "{}", said.stderr);
}

fn main_at(w: &World) -> String {
    git(&w.clone, &["fetch", "-q", "origin"]);
    git(&w.clone, &["rev-parse", "origin/main"])
}

#[test]
fn engine_code_with_no_hand_in_lands_alone_as_a_batch_gated_by_make_done_and_main_fast_forwarded() {
    let w = alone_world("lane-alone-engine", false);
    w.filing("specs/464-z/plan.md", "# plan\n");
    let code = w.filing("rust/x/src/lib.rs", "pub fn x() {}\n");
    let l = lane_of(&w);
    assert_eq!(step(&l), Ok(true), "{:?}", w.lane());
    assert_eq!(main_at(&w), code, "{:?}", w.lane());
    let b = log::batches(&w.lane()).pop().unwrap();
    assert!(!b.open(), "{:?}", b.lines);
    assert_eq!(b.lines[0]["mode"], MODE);
    assert_eq!(b.lines[0][ALONE], true, "{}", b.lines[0]);
    assert!(b.changes.is_empty());
    // the review reads develop's own commit of engine code, not the filing beside it
    assert_eq!(b.lines[0][REVIEW_ONLY], json!([code]));
    assert_eq!(b.lines[0]["engine"], json!(["rust/x/src/lib.rs"]));
    let run = b.lines.iter().find(|x| x["event"] == "run").unwrap();
    assert_eq!(run["gate"], "done");
    assert_eq!(run["code"], 0);
    let attempt = std::fs::read_to_string(run["attempt"].as_str().unwrap()).unwrap();
    assert!(
        attempt.contains("done spec=464-z batch=lane-1"),
        "{attempt}"
    );
    let owed = w.owed();
    assert_eq!(owed.len(), 1, "{owed:?}");
    assert!(owed[0].contains("no hand-in"), "{owed:?}");
    assert!(owed[0].contains("gated"), "{owed:?}");
    // 468 T129: develop's own commits landed owe the session nothing
    let said = w
        .lane()
        .into_iter()
        .rfind(|x| x["event"] == "owed")
        .unwrap();
    assert_eq!(said["info"], true, "{said}");
    // main taken into staging; the candidate's ref gone
    assert!(w.holds_main("refs/heads/staging"));
    assert_eq!(
        git(
            &w.clone,
            &["for-each-ref", "--format=%(refname)", "refs/l7r/batch/"]
        ),
        ""
    );
    let before = w.lane().len();
    assert_eq!(step(&l), Ok(false));
    assert_eq!(w.lane().len(), before);
    // more engine code after a green alone batch: nothing holds it, a batch of its own lands
    let more = w.filing("rust/x/src/more.rs", "pub fn more() {}\n");
    assert_eq!(step(&l), Ok(true), "{:?}", w.lane());
    assert_eq!(log::batches(&w.lane()).len(), 2);
    assert_eq!(main_at(&w), more);
}

#[test]
fn an_integrate_repair_alone_waits_for_its_tier_review_of_its_own_commit_and_a_clear_reply_lands_it(
) {
    let w = alone_world("lane-alone-repair", true);
    let sha = w.filing("a.txt", "a\n");
    integrated(&w, &sha);
    let l = lane_of(&w);
    assert_eq!(step(&l), Ok(true));
    assert_eq!(w.events(), ["batch", "owed"], "{:?}", w.lane());
    let b = open(&w);
    assert_eq!(b.lines[0][REVIEW_ONLY], json!([sha]));
    assert_eq!(b.state.to_string(), "awaiting its tier review");
    let bundled = std::fs::read_to_string(crate::review::bundle_path(&w.common, "lane-1")).unwrap();
    assert!(bundled.contains(&sha[..10]), "{bundled}");
    assert!(
        w.owed()[0].contains("tier review is owed"),
        "{:?}",
        w.owed()
    );
    // while it is owed nothing runs and nothing is said again
    let before = w.lane().len();
    assert_eq!(step(&l), Ok(false));
    assert_eq!(w.lane().len(), before);
    // nor where a run of it is taken again
    assert_eq!(crate::run::snapshot::again(&l, &open(&w), &[]), Ok(()));
    assert_eq!(w.lane().len(), before);
    assert_ne!(main_at(&w), sha);
    record(&w, "lane-1", "read it.\nVERDICT: CLEAR\n");
    assert_eq!(step(&l), Ok(true), "{:?}", w.lane());
    assert_eq!(main_at(&w), sha, "{:?}", w.lane());
    let run = w.lane().into_iter().find(|x| x["event"] == "run").unwrap();
    let attempt = std::fs::read_to_string(run["attempt"].as_str().unwrap()).unwrap();
    // the gate runs under the repair's own feature
    assert!(attempt.contains("done spec=461-x"), "{attempt}");
    assert!(!log::batches(&w.lane()).pop().unwrap().open());
}

#[test]
fn a_red_gate_files_one_integrate_repair_and_holds_the_tip_said_again_each_hold_wait_until_develop_moves(
) {
    use std::cell::Cell;
    let w = alone_world("lane-alone-red", false);
    w.filing("rust/x/src/lib.rs", "pub fn x() {}\n");
    let main = main_at(&w);
    std::fs::write(w.common.join("gate-red"), "").unwrap();
    let t = Cell::new(1000.0);
    let clock = || t.get();
    let l = lane_at(&w, &clock);
    assert_eq!(step(&l), Ok(true));
    assert_eq!(main_at(&w), main);
    let entries = repairs::read(&w.common);
    assert_eq!(entries.len(), 1, "{entries:?}");
    assert_eq!(entries[0]["kind"], "integrate");
    assert_eq!(entries[0]["why"], "red");
    let b = log::batches(&w.lane()).pop().unwrap();
    assert!(!b.open(), "{:?}", b.lines);
    assert_eq!(w.owed().len(), 1, "{:?}", w.owed());
    assert!(w.owed()[0].contains("integrate repair"), "{:?}", w.owed());
    // 465 T03 (f83): the queue offers it - held under `main`, its id its task
    assert_eq!(log::repairs_open(&w.common), ["r1"]);
    // held: no new batch, the idle clock held, nothing said again within the hour
    t.set(1000.0 + HOLD_WAIT_S - 1.0);
    assert_eq!(step(&l), Ok(true));
    assert_eq!(log::batches(&w.lane()).len(), 1);
    assert_eq!(w.owed().len(), 1, "{:?}", w.owed());
    t.set(1000.0 + HOLD_WAIT_S);
    assert_eq!(step(&l), Ok(true));
    assert_eq!(log::batches(&w.lane()).len(), 1);
    assert_eq!(w.owed().len(), 2, "{:?}", w.owed());
    assert_eq!(repairs::read(&w.common).len(), 1);
    // the repair's commit moves develop, its hand-in answering it: a new batch of its own, green, lands
    std::fs::remove_file(w.common.join("gate-red")).unwrap();
    let fixed = w.filing("rust/x/src/two.rs", "pub fn two() {}\n");
    integrated(&w, &fixed);
    assert!(log::repairs_open(&w.common).is_empty());
    assert_eq!(step(&l), Ok(true));
    assert_eq!(log::batches(&w.lane()).len(), 2);
    assert_eq!(main_at(&w), fixed);
}

// A red alone batch whose repair entry no file holds (the rule before 465 T03) holds `develop` while it stands at the batch's
// snapshot, and a move of develop releases it (r93: that road was reached by no test).
#[test]
fn a_red_alone_batch_with_no_repair_entry_holds_only_its_own_snapshot() {
    let w = alone_world("lane-alone-red-no-entry", false);
    w.filing("rust/x/src/lib.rs", "pub fn x() {}\n");
    std::fs::write(w.common.join("gate-red"), "").unwrap();
    let l = lane_of(&w);
    assert_eq!(step(&l), Ok(true));
    std::fs::remove_file(repairs::path(&w.common)).unwrap();
    assert!(repairs::read(&w.common).is_empty());
    // the tip the batch froze: held, no batch formed
    assert_eq!(step(&l), Ok(true));
    assert_eq!(log::batches(&w.lane()).len(), 1, "{:?}", w.lane());
    // develop moved: released, a batch of its own forms over the new tip
    std::fs::remove_file(w.common.join("gate-red")).unwrap();
    let fixed = w.filing("rust/x/src/two.rs", "pub fn two() {}\n");
    assert_eq!(step(&l), Ok(true));
    assert_eq!(log::batches(&w.lane()).len(), 2, "{:?}", w.lane());
    assert_eq!(main_at(&w), fixed);
}

// RED FIRST (465 T03, lane-48's f84): after a red, a move of develop that does not answer its repair - a plain filing - forms no
// new batch over the same unfixed code (another review, another gate, a second repair entry for one red): the new tip stands held,
// said once, until the repair's hand-in answers it and its commit is on develop.
#[test]
fn a_filing_moving_develop_past_a_red_alone_batch_forms_no_new_batch_until_its_repair_is_answered()
{
    let w = alone_world("lane-alone-red-filing", false);
    w.filing("rust/x/src/lib.rs", "pub fn x() {}\n");
    std::fs::write(w.common.join("gate-red"), "").unwrap();
    let l = lane_of(&w);
    assert_eq!(step(&l), Ok(true));
    assert_eq!(repairs::read(&w.common).len(), 1);
    // a plain filing moves develop: held, said once for the new tip, no batch, no second entry
    w.filing("specs/464-z/plan.md", "# plan\n");
    assert_eq!(step(&l), Ok(true), "{:?}", w.lane());
    assert_eq!(log::batches(&w.lane()).len(), 1, "{:?}", w.lane());
    assert_eq!(repairs::read(&w.common).len(), 1);
    assert_eq!(w.owed().len(), 2, "{:?}", w.owed());
    assert!(
        w.owed()[1].contains("integrate repair r1"),
        "{:?}",
        w.owed()
    );
    let before = w.lane().len();
    assert_eq!(step(&l), Ok(true));
    assert_eq!(w.lane().len(), before);
    // its hand-in answers it before its commit is on develop: still held
    std::fs::remove_file(w.common.join("gate-red")).unwrap();
    integrated(&w, &"f".repeat(40));
    assert!(log::repairs_open(&w.common).is_empty());
    w.filing("specs/464-z/research.md", "# research\n");
    assert_eq!(step(&l), Ok(true));
    assert_eq!(log::batches(&w.lane()).len(), 1, "{:?}", w.lane());
    // its commit on develop: the next batch forms over it, green, lands
    let fixed = w.filing("rust/x/src/two.rs", "pub fn two() {}\n");
    integrated(&w, &fixed);
    assert_eq!(step(&l), Ok(true));
    assert_eq!(log::batches(&w.lane()).len(), 2, "{:?}", w.lane());
    assert_eq!(main_at(&w), fixed);
}

#[test]
fn a_red_review_files_one_integrate_repair_and_moves_no_main() {
    let w = alone_world("lane-alone-review-red", true);
    let sha = w.filing("rust/x/src/lib.rs", "pub fn x() {}\n");
    let main = main_at(&w);
    let l = lane_of(&w);
    assert_eq!(step(&l), Ok(true));
    record(
        &w,
        "lane-1",
        &format!("FINDING {} | scope | dependent: no | occurred: no | the empty case\nVERDICT: FINDINGS\n", &sha[..10]),
    );
    assert_eq!(step(&l), Ok(true), "{:?}", w.lane());
    assert_eq!(main_at(&w), main);
    let entries = repairs::read(&w.common);
    assert_eq!(entries.len(), 1, "{entries:?}");
    assert_eq!(entries[0]["why"], "review");
    // read where its findings are: the tier review's log (465 T03)
    assert!(
        entries[0]["attempt"]
            .as_str()
            .is_some_and(|a| a.ends_with("findings.jsonl")),
        "{}",
        entries[0]
    );
    assert_eq!(log::repairs_open(&w.common), ["r1"]);
    assert!(
        entries[0]["units"].to_string().contains("review f1 scope"),
        "{}",
        entries[0]
    );
    // no gate ran over a red review
    assert!(!w.events().contains(&"run".to_owned()), "{:?}", w.events());
    assert!(!log::batches(&w.lane()).pop().unwrap().open());
    let before = w.lane().len();
    assert_eq!(step(&l), Ok(true));
    assert_eq!(w.lane().len(), before);
}

#[test]
fn main_moved_while_the_review_was_owed_and_not_merging_clean_files_one_integrate_repair_why_main()
{
    let w = alone_world("lane-alone-main", true);
    w.filing("rust/x/src/lib.rs", "pub fn x() {}\n");
    let l = lane_of(&w);
    assert_eq!(step(&l), Ok(true));
    // main moved by another route, at the same file
    let other = w.dir.path().join("other");
    let at = other.to_string_lossy().into_owned();
    git(
        &w.clone,
        &["worktree", "add", "-q", "--detach", &at, "origin/main"],
    );
    put(&other, "rust/x/src/lib.rs", "pub fn y() {}\n");
    git(&other, &["add", "-A"]);
    git(&other, &["commit", "-qm", "elsewhere"]);
    git(&other, &["push", "-q", "origin", "HEAD:main"]);
    let main = main_at(&w);
    record(&w, "lane-1", "read it.\nVERDICT: CLEAR\n");
    assert_eq!(step(&l), Ok(true), "{:?}", w.lane());
    assert_eq!(main_at(&w), main);
    let entries = repairs::read(&w.common);
    assert_eq!(entries.len(), 1, "{entries:?}");
    assert_eq!(entries[0]["why"], "main");
    assert_eq!(entries[0]["feature"], "464-z");
    assert!(!log::batches(&w.lane()).pop().unwrap().open());
    assert!(!w.events().contains(&"run".to_owned()), "{:?}", w.events());
}

// The gate's stand-in killed: a `gate-killed` file in the common directory kills `make` itself, so it ends with no exit code.
const KILLED: &str = "\t@if [ -f \"$$(git rev-parse --git-common-dir)/gate-killed\" ]; then kill -9 $$PPID; sleep 1; fi\n";

#[test]
fn a_push_of_the_green_candidate_refused_files_one_integrate_repair_why_push_and_holds_the_tip() {
    let w = alone_world("lane-alone-push", false);
    w.filing("rust/x/src/lib.rs", "pub fn x() {}\n");
    let main = main_at(&w);
    let hook = w.dir.path().join("origin.git/hooks/pre-receive");
    std::fs::write(&hook, "#!/bin/sh\necho refused by origin >&2\nexit 1\n").unwrap();
    std::process::Command::new("chmod")
        .arg("+x")
        .arg(&hook)
        .status()
        .unwrap();
    let l = lane_of(&w);
    assert_eq!(step(&l), Ok(true), "{:?}", w.lane());
    assert_eq!(main_at(&w), main);
    let run = w.lane().into_iter().find(|x| x["event"] == "run").unwrap();
    assert_eq!(run["code"], 0);
    let push = w.lane().into_iter().find(|x| x["event"] == "push").unwrap();
    assert_eq!(push["failed"], true, "{push}");
    let entries = repairs::read(&w.common);
    assert_eq!(entries.len(), 1, "{entries:?}");
    assert_eq!(entries[0]["kind"], "integrate");
    assert_eq!(entries[0]["why"], "push");
    assert!(
        entries[0]["units"].to_string().contains("failed to push"),
        "{}",
        entries[0]
    );
    let b = log::batches(&w.lane()).pop().unwrap();
    assert!(!b.open(), "{:?}", b.lines);
    assert_eq!(w.owed().len(), 1, "{:?}", w.owed());
    assert!(w.owed()[0].contains("ended push"), "{:?}", w.owed());
    // the tip held: no batch formed again over it, no second push tried
    let before = w.lane().len();
    assert_eq!(step(&l), Ok(true));
    assert_eq!(w.lane().len(), before);
}

#[test]
fn a_gate_the_tree_s_lock_refused_is_waited_out_and_the_same_candidate_gated_again_and_landed() {
    let lock = super::super::busy_gate::lock_lines("lock-at");
    let w = alone_world_with("lane-alone-lock", false, &lock);
    let code = w.filing("rust/x/src/lib.rs", "pub fn x() {}\n");
    std::fs::write(w.common.join("lock-at"), "0").unwrap();
    let l = lane_of(&w);
    assert_eq!(step(&l), Ok(true), "{:?}", w.lane());
    let again: Vec<Value> = w
        .lane()
        .into_iter()
        .filter(|x| x["event"] == "again")
        .collect();
    assert_eq!(again.len(), 1, "{:?}", w.events());
    assert_eq!(again[0]["why"], "gate");
    // no red read of the refusal: no repair, two runs, main moved
    assert!(repairs::read(&w.common).is_empty());
    let runs = w.lane().into_iter().filter(|x| x["event"] == "run").count();
    assert_eq!(runs, 2, "{:?}", w.events());
    assert_eq!(main_at(&w), code);
    assert!(!log::batches(&w.lane()).pop().unwrap().open());
}

#[test]
fn a_gate_the_lock_refused_with_no_live_holder_stops_the_runner_with_the_alone_batch_open() {
    let lock = super::super::busy_gate::lock_lines("lock-at");
    let w = alone_world_with("lane-alone-lock-dead", false, &lock);
    w.filing("rust/x/src/lib.rs", "pub fn x() {}\n");
    let main = main_at(&w);
    std::fs::write(w.common.join("lock-at"), "0").unwrap();
    std::fs::write(w.common.join("lock-dead"), "").unwrap();
    let l = lane_of(&w);
    let err = step(&l).unwrap_err();
    assert!(err.contains("gate lock"), "{err}");
    assert!(repairs::read(&w.common).is_empty());
    assert_eq!(main_at(&w), main);
    assert_eq!(open(&w).id, "lane-1");
    let owed: Vec<Value> = w
        .lane()
        .into_iter()
        .filter(|x| x["event"] == "owed")
        .collect();
    assert_eq!(owed.len(), 1, "{owed:?}");
    assert_eq!(owed[0][crate::lines::STOPPED], true);
}

#[test]
fn a_make_done_killed_stops_the_runner_with_the_batch_open_and_a_restarted_runner_s_resume_lands_it(
) {
    let w = alone_world_with("lane-alone-killed", false, KILLED);
    let code = w.filing("rust/x/src/lib.rs", "pub fn x() {}\n");
    let main = main_at(&w);
    std::fs::write(w.common.join("gate-killed"), "").unwrap();
    let l = lane_of(&w);
    let err = step(&l).unwrap_err();
    assert!(
        err.starts_with("lane: batch lane-1: make done ended with no exit code at attempt 1"),
        "{err}"
    );
    let run = w.lane().into_iter().find(|x| x["event"] == "run").unwrap();
    assert_eq!(run["code"], -1);
    let last = w.lane().pop().unwrap();
    assert_eq!(last["event"], "owed");
    assert_eq!(last[crate::lines::STOPPED], true);
    assert!(repairs::read(&w.common).is_empty());
    assert_eq!(main_at(&w), main);
    // the batch open: a poll forms no other batch over it
    let before = w.lane().len();
    assert_eq!(step(&l), Ok(false));
    assert_eq!(w.lane().len(), before);
    // a restarted runner resumes it: run::resume -> snapshot::again -> alone::run, attempt 2, landed
    std::fs::remove_file(w.common.join("gate-killed")).unwrap();
    let b = open(&w);
    resume(&l, &b, &b.changes).unwrap();
    assert_eq!(main_at(&w), code, "{:?}", w.lane());
    let runs: Vec<Value> = w
        .lane()
        .into_iter()
        .filter(|x| x["event"] == "run")
        .collect();
    assert_eq!(runs.len(), 2);
    assert_eq!(runs[1]["n"], 2);
    assert_eq!(runs[1]["code"], 0);
    assert!(!log::batches(&w.lane()).pop().unwrap().open());
}

#[test]
fn an_alone_batch_awaiting_its_review_reads_as_reviewing() {
    let w = alone_world("lane-alone-status", true);
    w.filing("rust/x/src/lib.rs", "pub fn x() {}\n");
    let l = lane_of(&w);
    assert_eq!(step(&l), Ok(true));
    // the state `make lane` prints and the wait passes by (each crate's own tests read it, 494 T35): no death, no stall
    let open = log::batches(&w.lane()).pop().unwrap();
    assert_eq!(open.state, log::BatchState::Reviewing);
    assert!(open.changes.is_empty());
}

// The gate's red test of the crate `lib/two`, written to the feature's event log in the lane's tree when `gate-red` stands, as
// the checks write theirs - so the red is read by crate, not as the bare exit.
const PHASE_RED: &str = concat!(
    "\t",
    r#"@c=$$(git rev-parse --path-format=absolute --git-common-dir); if [ -f "$$c/gate-red" ]; then mkdir -p "$$c/l7r-events"; now=$$(date -u +%Y-%m-%dT%H:%M:%S.%N | cut -c1-23)Z; echo '{"ev":"Phase","src":"rust","step":"test","t0":"@T@","t1":"@T@","code":101,"clone":"@TREE@","crates":["lib/two"]}' | sed "s|@TREE@|$$(pwd)|; s|@T@|$$now|g" >> "$$c/l7r-events/$$SPECIFY_FEATURE.jsonl"; fi"#,
    "\n"
);

// 465 T01: a red gate whose Phase lines name a crate files its integrate repair with those units, not the bare exit.
#[test]
fn a_red_gate_read_by_its_phase_lines_files_the_repair_with_their_units() {
    let w = alone_world_with("lane-alone-red-units", false, PHASE_RED);
    w.filing("rust/x/src/lib.rs", "pub fn x() {}\n");
    let main = main_at(&w);
    std::fs::write(w.common.join("gate-red"), "").unwrap();
    let l = lane_of(&w);
    assert_eq!(step(&l), Ok(true), "{:?}", w.lane());
    assert_eq!(main_at(&w), main);
    let entries = repairs::read(&w.common);
    assert_eq!(entries.len(), 1, "{entries:?}");
    assert_eq!(entries[0]["why"], "red");
    let units = entries[0]["units"].to_string();
    assert!(units.contains("lib/two"), "{units}");
    assert!(!units.contains("make done exit"), "{units}");
    let run = w.lane().into_iter().find(|x| x["event"] == "run").unwrap();
    assert!(run["red"].to_string().contains("lib/two"), "{run}");
}

// 465 T01: a runner whose tree's tool moved forms no alone batch - no `batch` line - and leaves it to the tree's own build.
#[test]
fn a_runner_whose_tree_s_tool_moved_forms_no_alone_batch() {
    let w = super::super::outrun::stamped(
        "lane-alone-outrun",
        r#"{"commit": "bbbbbbbbbbbb2222", "dirty": {}}"#,
    );
    w.staged();
    w.filing("rust/x/src/lib.rs", "pub fn x() {}\n");
    let main = main_at(&w);
    let moved = std::cell::RefCell::new(None);
    let l = Lane {
        common: &w.common,
        now: &now,
        env: &super::super::outrun::old,
        moved: &moved,
    };
    assert_eq!(step(&l), Ok(false), "{:?}", w.lane());
    assert!(log::batches(&w.lane()).is_empty(), "{:?}", w.lane());
    assert!(moved.take().is_some());
    assert_eq!(main_at(&w), main);
}

// 463 T052, the develop branch layout: engine code with no hand-in is read against `origin/main` in the
// coordinator's tree, a linked worktree, landed alone, and the mirror refreshed by the script there - not in the main checkout.
#[test]
fn engine_code_lands_alone_and_its_mirror_is_refreshed_from_the_coordinator_s_tree() {
    let w = alone_world("lane-alone-layout", false);
    super::mirror_recorded(&w);
    w.staged();
    let coordinator = w.clone.clone();
    let code = w.filing("rust/x/src/lib.rs", "pub fn x() {}\n");
    assert_eq!(step(&lane_of(&w)), Ok(true), "{:?}", w.lane());
    assert_eq!(main_at(&w), code, "{:?}", w.lane());
    let b = log::batches(&w.lane()).pop().unwrap();
    assert_eq!(b.lines[0][ALONE], true, "{}", b.lines[0]);
    let landed = b.lines.iter().find(|x| x["event"] == "landed").unwrap();
    assert_eq!(landed["mirror"], true, "{landed}");
    assert_eq!(super::mirrored_in(&w), coordinator.canonicalize().unwrap());
}

// RED FIRST (468 T212): the lane's own `make done` - an alone batch's gate, as the gate beside a review and a red's - lints only the
// crates the batch changed since main, as `make land`'s gate has since 462 T609 (`LINT_OWN=origin/main`).
#[test]
fn the_lane_s_own_gate_lints_only_the_crates_the_batch_changed() {
    let seen =
        "\t@printf '%s' \"$$LINT_OWN\" > \"$$(git rev-parse --git-common-dir)/t212-lint-own\"\n";
    let w = alone_world_with("lane-alone-lint-own", false, seen);
    w.filing("rust/x/src/lib.rs", "pub fn x() {}\n");
    assert_eq!(step(&lane_of(&w)), Ok(true), "{:?}", w.lane());
    let got = std::fs::read_to_string(w.common.join("t212-lint-own")).unwrap();
    assert_eq!(got, "origin/main");
}

// THE GATE ALONE THE DISK FLOOR REFUSED (477 T755, `disk_floor.rs`): no red read of the refusal, no repair filed - the runner stops
// with the batch open, main unmoved, as at the landing (477 T664 r604).
#[test]
fn a_gate_the_disk_floor_refused_stops_the_runner_with_the_alone_batch_open_and_files_no_repair() {
    let floor = super::super::disk_floor::floor_lines("floor-at");
    let w = alone_world_with("lane-alone-floor", false, &floor);
    w.filing("rust/x/src/lib.rs", "pub fn x() {}\n");
    let main = main_at(&w);
    std::fs::write(w.common.join("floor-at"), "0").unwrap();
    let l = lane_of(&w);
    let err = step(&l).unwrap_err();
    assert!(err.contains("disk floor"), "{err}");
    assert!(repairs::read(&w.common).is_empty());
    assert_eq!(main_at(&w), main);
    assert_eq!(open(&w).id, "lane-1");
}

// 494 T61: the gate alone the floor refused drops the free clean tree past the builder count and gates again.
#[test]
fn a_gate_alone_the_disk_floor_refused_drops_the_free_tree_past_the_count_and_gates_again() {
    use super::super::disk_floor::{floor_lines, spare};
    let w = alone_world_with("lane-alone-shed", false, &floor_lines("floor-at"));
    w.filing("rust/x/src/lib.rs", "pub fn x() {}\n");
    let (cache, b9) = spare(&w);
    w.filing("rust/x/src/more.rs", "pub fn y() {}\n");
    let main = main_at(&w);
    std::fs::write(w.common.join("floor-at"), "0").unwrap();
    let named = cache.to_string_lossy().into_owned();
    let env = |k: &str| {
        if k == "L7R_BUILDER_CACHE" {
            return Some(named.clone());
        }
        quiet_env(k)
    };
    let l = Lane {
        env: &env,
        ..lane_of(&w)
    };
    assert_eq!(step(&l), Ok(true));
    assert!(!b9.exists());
    assert!(repairs::read(&w.common).is_empty());
    assert_ne!(main_at(&w), main);
}
