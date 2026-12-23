// 485 T04: a task whose procedure replaces the plan review is judged on its close-out record (plan D5): the tick, `plan decided`
// (the landing's first pass) and the push hold it until `make procedure-close` writes its row, a CLEAR verdict on its section
// standing for nothing; its own blocks are owed by no judgment and ride in no `make plan-delta` bundle; `make decide` names the
// close-out and passes.

use std::path::{Path, PathBuf};

use serde_json::{json, Value};

use super::super::history::History;
use super::super::status::delta_keys;
use super::super::tests::{current, feature_at, git, repo, run, write_json, PLAN_TASKS};
use super::super::tick_gate;
use super::{closed, replacing, AS};

// A procedure file of T01's shape: `replaces` its opening line's word, its close-out naming the recorder.
fn procedure_file(replaces: &str) -> String {
    format!("# x\n\n## Opening check\n\nreplaces: {replaces}\n\n- One ident.\n\n## Working checklist\n\n- Read once.\n  - Pitfall: twice.\n\n## Close-out\n\n- The record: `make procedure-close F=<feature> T=<task>`.\n")
}

// A repository with procedures `conv` (replaces the plan review) and `keep` (replaces nothing), feature 375's plan reviewed CLEAR
// block by block and committed, and `tasks` its tasks.md.
fn reviewed(tasks: &str) -> (l7r_base::tempdir::TempDir, PathBuf) {
    let root = repo();
    let procedures = root.join("docs/process/procedures");
    std::fs::create_dir_all(&procedures).unwrap();
    std::fs::write(procedures.join("conv.md"), procedure_file("plan review")).unwrap();
    std::fs::write(procedures.join("keep.md"), procedure_file("nothing")).unwrap();
    let dir = feature_at(&root, Some(PLAN_TASKS), None, "375-x");
    std::fs::write(dir.join("tasks.md"), tasks).unwrap();
    let src = write_json(&root, "v.json", &current(&[], "CLEAR", PLAN_TASKS));
    assert_eq!(
        run(&root, &["record", "375", &src, "--as", "spec-fidelity"]).code,
        0
    );
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-q", "-m", "the plan as reviewed"]);
    (root, dir)
}

// The close-out row `make procedure-close` writes, put into the record by hand.
fn close_out(dir: &Path, task: &str) {
    let path = dir.join("plan-review.json");
    let mut review: Value = serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
    review["tasks"][task] = json!({"verdict": "CLEAR", "as": AS});
    std::fs::write(&path, review.to_string()).unwrap();
}

// T06's section changed past its review, a decision of its own added.
fn edit_t06(dir: &Path) {
    let changed = PLAN_TASKS.replace(
        "- a well by the kitchen",
        "- two wells, one by the gate (GUESS)",
    );
    std::fs::write(dir.join("plan.md"), changed).unwrap();
}

// 500 T62: a close-out task's hold names the conversion, whose record is its own.
// Asserts PLAN_REVIEWED_BEFORE_TICK.tick_held.
#[test]
fn a_close_out_task_s_hold_names_its_conversion() {
    let own = l7r_records::procedure::close_out::title("375", "T06", "XX_FIXTURE");
    let (root, dir) = reviewed(&format!("- [ ] T05 the bath\n- [ ] T07 {own}\n"));
    std::fs::write(
        root.join("docs/process/procedures/close-out.md"),
        procedure_file("plan review"),
    )
    .unwrap();
    let why = super::held(&dir, "T07").unwrap();
    assert!(why.contains("make procedure-close F=375 T=T06 "), "{why}");
    close_out(&dir, "T07");
    assert_eq!(super::held(&dir, "T07"), None);
}

const TAGGED: &str = "# Tasks\n\n- [ ] T05 the bath\n- [x] T06 [procedure: conv] the wells\n";

// RED FIRST: the tick of a procedure task is held on its close-out record, its plan review CLEAR; once the record stands, its own
// section's change holds nothing - while the same change under an untagged task is owed, as before.
// Asserts PLAN_REVIEWED_BEFORE_TICK.tick_held.
#[test]
fn a_procedure_task_s_tick_asks_its_close_out_not_its_review() {
    let (root, dir) = reviewed(TAGGED);
    let (ok, why) = tick_gate(&dir, &root, None, "T06");
    let owed = why.contains("T06 runs procedure conv, which replaces the plan review");
    assert!(!ok && owed, "{why}");
    assert!(why.contains("make procedure-close F=375 T=T06"), "{why}");
    // a CLEAR task verdict of the plan review stands for nothing
    let path = dir.join("plan-review.json");
    let mut review: Value = serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
    review["tasks"]["T06"] = json!({"verdict": "CLEAR"});
    std::fs::write(&path, review.to_string()).unwrap();
    assert!(!tick_gate(&dir, &root, None, "T06").0);
    close_out(&dir, "T06");
    edit_t06(&dir);
    assert_eq!(tick_gate(&dir, &root, None, "T06"), (true, String::new()));
    // untagged, the changed section is owed as any task's
    std::fs::write(
        dir.join("tasks.md"),
        TAGGED.replace("[procedure: conv] ", ""),
    )
    .unwrap();
    let (ok, why) = tick_gate(&dir, &root, None, "T06");
    assert!(!ok && why.contains("## T06 the wells"), "{why}");
}

// RED FIRST: `l7r-gate plan decided` - the landing's first pass's ask - refuses an unrecorded procedure task with its close-out
// command and passes it once recorded, its section never read; `make decide` names the close-out, writes nothing and passes.
// Asserts PLAN_REVIEWED_BEFORE_TICK.tick_held.
#[test]
fn plan_decided_and_decide_answer_a_procedure_task_by_its_close_out() {
    let (root, dir) = reviewed(TAGGED);
    edit_t06(&dir);
    let top = root.display().to_string();
    let said = run(&root, &["decided", &top, "375", "T06"]);
    assert_eq!(said.code, 1, "{}", said.stdout);
    let out = said.stdout;
    let owed = out.starts_with("375-x T06: T06 runs procedure conv");
    assert!(owed, "{out}");
    close_out(&dir, "T06");
    assert_eq!(run(&root, &["decided", &top, "375", "T06"]).code, 0);
    let said = run(&root, &["decide", "375", "T06"]);
    assert_eq!(said.code, 0, "{}", said.stderr);
    let out = said.stdout;
    let named = out.contains("decide: T06 runs procedure conv, which replaces the plan review");
    let named = named && out.contains("make procedure-close F=375 T=T06");
    assert!(named, "{out}");
    assert!(!root.join("bundles").exists());
}

// RED FIRST: `make plan-delta` bundles none of a procedure task's own blocks, recorded or not; untagged, it bundles them.
// Asserts PLAN_REVIEWED_BEFORE_TICK.tick_held.
#[test]
fn plan_delta_leaves_out_a_procedure_task_s_blocks() {
    let (_root, dir) = reviewed(TAGGED);
    edit_t06(&dir);
    let history = History::new(&dir.join("plan.md"), "HEAD");
    assert!(delta_keys(&dir, &history).is_empty());
    std::fs::write(
        dir.join("tasks.md"),
        TAGGED.replace("[procedure: conv] ", ""),
    )
    .unwrap();
    assert_eq!(
        delta_keys(&dir, &history),
        vec!["## T06 the wells".to_owned()]
    );
}

// Only a file saying `replaces: plan review` replaces it: `replaces: nothing`, a listed kind with no file, a name with neither and a
// tag not written as one all run the default.
// Asserts PLAN_REVIEWED_BEFORE_TICK.tick_held.
#[test]
fn only_a_procedure_replacing_the_review_is_read_as_one() {
    let (root, _dir) = reviewed(TAGGED);
    let lines = "- [ ] T01 [procedure: conv] a\n  - [x] T02 [kind: local/tooling] [procedure: conv] b\n- [ ] T03 [procedure: keep] c\n- [ ] T04 [procedure: research] d\n- [ ] T05 [procedure: nobody] e\n- [ ] T07 [procedure: Bad Name] f\n[procedure: conv] no box\n";
    let found = replacing(&root, lines, "375");
    assert_eq!(found.number, "375");
    let tasks: Vec<&str> = found.tasks.keys().map(String::as_str).collect();
    assert_eq!(tasks, ["T01", "T02"]);
    assert!(found.tasks.values().all(|n| n == "conv"));
    // closed: the row's `as` and CLEAR both
    let row = |v: Value| json!({"tasks": {"T01": v}});
    assert!(closed(&row(json!({"verdict": "CLEAR", "as": AS})), "T01"));
    assert!(!closed(
        &row(json!({"verdict": "CLEAR", "as": "spec-fidelity"})),
        "T01"
    ));
    assert!(!closed(
        &row(json!({"verdict": "BLOCKED", "as": AS})),
        "T01"
    ));
    assert!(!closed(&json!({}), "T01"));
}

// The crate's own asks (`plan::procedure_owed`, `plan::replaces_plan_review`): a tagged task owed its close-out until its row
// stands and replacing the review either way, an untagged one neither; a bare directory name stands in the working tree.
// Asserts PLAN_REVIEWED_BEFORE_TICK.tick_held.
#[test]
fn the_crate_s_asks_name_a_procedure_task_and_its_close_out() {
    let (_root, dir) = reviewed(TAGGED);
    let owed = super::super::procedure_owed(&dir, "T06").unwrap_or_default();
    assert!(owed.contains("T06 runs procedure conv"), "{owed}");
    assert!(super::super::replaces_plan_review(&dir, "T06"));
    assert!(!super::super::replaces_plan_review(&dir, "T05"));
    assert_eq!(super::super::procedure_owed(&dir, "T05"), None);
    close_out(&dir, "T06");
    assert_eq!(super::super::procedure_owed(&dir, "T06"), None);
    assert!(super::super::replaces_plan_review(&dir, "T06"));
    assert_eq!(super::root_of(Path::new("x")), Path::new("."));
}

// A push landing two procedure tasks, neither closed out, holds the first naming the other; T06's section removed by the push is
// one of its own blocks, owed nothing.
// Asserts PLAN_REVIEWED_BEFORE_TICK.push_held.
#[test]
fn a_push_of_two_open_procedure_tasks_names_both_and_owes_a_removed_own_section_nothing() {
    let (root, dir) = reviewed(
        "# Tasks\n\n- [ ] T05 [procedure: conv] the bath\n- [ ] T06 [procedure: conv] the wells\n",
    );
    let base = git(&root, &["rev-parse", "HEAD"]);
    std::fs::write(
        dir.join("tasks.md"),
        "# Tasks\n\n- [x] T05 [procedure: conv] the bath\n- [x] T06 [procedure: conv] the wells\n",
    )
    .unwrap();
    let plan = PLAN_TASKS.replace("## T06 the wells\n\n- a well by the kitchen\n", "");
    std::fs::write(dir.join("plan.md"), plan).unwrap();
    git(&root, &["commit", "-qam", "both landed"]);
    let found: Vec<String> =
        super::super::task::push_owed(&root, &format!("{}...HEAD", base.trim()), "HEAD")
            .into_iter()
            .map(|(_, rule, reason)| format!("{rule} {reason}"))
            .collect();
    let named =
        found.len() == 1 && found[0].starts_with("procedure-close-owed T05 runs procedure conv");
    assert!(named && found[0].contains("; and so do T06"), "{found:?}");
}

// RED FIRST (483 T60): `make plan-delta` owes no Approach block of an open procedure task, its plan review replaced, though a
// section heads it (a repair's own, 477 T342); untagged, the same task owes one as before. On 2026-12-13 483 T59's repair r488
// section refused every builder's `make plan-delta` on feature 483 for its missing block.
// Asserts PLAN_REVIEWED_BEFORE_TICK.tick_held and PLAN_LINTED_BEFORE_REVIEW.block_owed.
#[test]
fn plan_delta_owes_no_approach_block_of_a_procedure_task() {
    let (_root, dir) = reviewed("- [ ] T05 the bath\n- [ ] T06 [procedure: conv] the wells\n");
    let plan =
        "# Plan\n\n### T05 Approach (checklist part A)\n\n1. x\n\n### T06 repair r1 (a red)\n\nx\n";
    let refusal = super::super::lint::plan_refusal(&dir, plan, &[], &str::is_empty);
    assert_eq!(refusal, "");
    std::fs::write(
        dir.join("tasks.md"),
        "- [ ] T05 the bath\n- [ ] T06 the wells\n",
    )
    .unwrap();
    let refusal = super::super::lint::plan_refusal(&dir, plan, &[], &str::is_empty);
    let owed = refusal.contains("no `### Txx Approach (checklist part A)` block");
    assert!(owed, "{refusal}");
}

// RED FIRST (485 T82, T57's process-drift rerun): past review-tier builder the push asked only the tier's batched review, so a
// hand-ticked procedure task with no close-out row reached main; it is held there as at `builder`, and passes once closed out.
// Asserts PLAN_REVIEWED_BEFORE_TICK.push_held.
#[test]
fn past_the_builder_s_tier_the_push_holds_a_procedure_task_on_its_close_out() {
    let (root, dir) =
        reviewed("# Tasks\n\n- [ ] T05 the bath\n- [ ] T06 [procedure: conv] the wells\n");
    let tiers = json!({"review-tier": {"state": "develop-to-main"}});
    std::fs::write(root.join(l7r_lane::switches::FILE), tiers.to_string()).unwrap();
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "the tier"]);
    let base = git(&root, &["rev-parse", "HEAD"]);
    let range = format!("{}...HEAD", base.trim());
    std::fs::write(dir.join("tasks.md"), TAGGED).unwrap();
    git(&root, &["commit", "-qam", "T06 ticked by hand"]);
    let held = run(&root, &["push", &range]);
    assert_eq!(held.code, 1, "{}", held.stdout);
    assert!(
        held.stdout
            .contains("\tprocedure-close-owed\tT06 runs procedure conv"),
        "{}",
        held.stdout
    );
    close_out(&dir, "T06");
    git(&root, &["commit", "-qam", "T06 closed out"]);
    let clear = run(&root, &["push", &range]);
    assert_eq!((clear.code, clear.stdout.as_str()), (0, ""));
}

// 485 T80 (`escape_when_held`): the tick's ask of a procedure task - held on its close-out with no reason, a bare token refused,
// a reason honored and recorded with the hold; nothing owed, a reason told to go and nothing written.
// Asserts PLAN_REVIEWED_BEFORE_TICK.escape_when_held.
#[test]
fn plan_review_ok_opens_the_close_out_hold_recorded() {
    let (root, dir) = reviewed(TAGGED);
    let ask = |escaped: Option<&str>| super::gate_in(&dir, &root, escaped, "T06");
    let (ok, why) = ask(None);
    assert!(!ok && why.contains("T06 runs procedure conv"), "{why}");
    assert!(!ask(Some("")).0);
    let (ok, why) = ask(Some("x"));
    assert!(!ok && why.contains("needs a REASON"), "{why}");
    let (ok, why) = ask(Some("the close-out ran by hand already"));
    assert!(ok && why.contains("T06's close-out BYPASSED"), "{why}");
    let records: Vec<Value> = std::fs::read_dir(l7r_records::records::log_dir(&root, "bypass-log"))
        .unwrap()
        .flatten()
        .flat_map(|month| std::fs::read_dir(month.path()).unwrap().flatten())
        .map(|e| serde_json::from_str(&std::fs::read_to_string(e.path()).unwrap()).unwrap())
        .collect();
    assert_eq!(records.len(), 1);
    let held = json!([{"feature": "specs/375-x", "rule": "procedure-close-owed", "blocks": []}]);
    assert_eq!(
        (&records[0]["held"], &records[0]["task"]),
        (&held, &json!("T06"))
    );
    close_out(&dir, "T06");
    assert_eq!(ask(None), (true, String::new()));
    let dropped = (
        true,
        "tick: the plan gate owes nothing - drop PLAN_REVIEW_OK".to_owned(),
    );
    assert_eq!(ask(Some("a standing reason carried on")), dropped);
}

// PINNED (485 T176, green on the old code - its premise held false): a procedure task whose line tasks.md rolled into a `tasks/`
// part (477 T330) is read as replacing the plan review, its tick held on its close-out, as from tasks.md itself - `replacing_in`
// reads `once::tasks`, tasks.md with every listed part read back. A part file the list does not name holds no open task
// (`tasks::open_text` reads it neither): 485's three stale parts, left by a hand un-split (fdce6c393f), were what read as the miss.
// Asserts PLAN_REVIEWED_BEFORE_TICK.tick_held.
#[test]
fn a_procedure_task_rolled_into_a_listed_part_is_held_on_its_close_out() {
    use l7r_records::features::archive::tasks_parts::{END, MARK};
    let (root, dir) = reviewed("# Tasks\n\n- [ ] T05 the bath\n");
    let part =
        "<!-- Part 1 of tasks.md, its open tasks -->\n\n- [ ] T06 [procedure: conv] the wells\n";
    std::fs::create_dir_all(dir.join("tasks")).unwrap();
    std::fs::write(dir.join("tasks/01-t06-to-t06.md"), part).unwrap();
    let head = |listed: &str| format!("# Tasks\n\n{MARK}\n{listed}{END}\n- [ ] T05 the bath\n");
    std::fs::write(dir.join("tasks.md"), head("- `tasks/01-t06-to-t06.md`\n")).unwrap();
    assert!(super::replaces_review(&dir, "T06"));
    let (ok, why) = tick_gate(&dir, &root, None, "T06");
    let refused = !ok && why.contains("make procedure-close F=375 T=T06");
    assert!(refused, "{why}");
    close_out(&dir, "T06");
    assert_eq!(tick_gate(&dir, &root, None, "T06"), (true, String::new()));
    // the same part unlisted is no open task
    std::fs::write(dir.join("tasks.md"), head("")).unwrap();
    assert!(!super::replaces_review(&dir, "T06"));
}
