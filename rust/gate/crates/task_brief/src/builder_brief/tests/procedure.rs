// The brief of a task whose line carries `[procedure: process-decision-conversion]` runs the conversion's opening check before the
// tree is taken, refusing a scope past one decision's directory, and carries the procedure in place of the default's opening steps
// (its plan section, `make decide` and plan review); a default task's block holds nothing of it.

use std::path::Path;

use l7r_gate_core::ci::fixtures::{git, put};

use super::{env, past, pool_of, real_length, run, words, world, HAND_IN};

// The conversion's procedure file, its three parts, its `replaces:` line and the close-out's recorder, cut to a step each.
const CONVERSION: &str = "# The process-decision conversion procedure\n\nPreamble.\n\n## Opening check\n\nreplaces: plan review\n\n- One ident in backticks.\n- Each path of files=.\n  - Pitfall: a wider scope.\n- process-format.md read.\n\n## Working checklist\n\n- Source notes.\n  - Pitfall: rereading.\n- Cheap checks first.\n  - Pitfall: a slow red.\n- Reasons sourced.\n  - Pitfall: memory.\n\nThe builder hands in.\n\n## Close-out\n\n- process-format.\n- The quiz.\n- The triage.\n- The record, by make procedure-close.\n";

const TASKS: &str = "# Tasks\n\n- [ ] T01 the reader misreads a quoted path\n- [ ] T20 [procedure: process-decision-conversion] convert `NO_POLLING` to the format\n- [ ] T21 [procedure: process-decision-conversion] convert `NO_POLLING` and `OTHER_ONE`\n- [ ] T22 [procedure: process-decision-conversion] convert the polling decision\n- [ ] T23 [procedure: process-decision-conversion] convert `NOT_THERE`\n- [ ] T24 [procedure: process-decision-conversion] convert `NO_POLLING`, reaching its guard\n- [ ] T25 [procedure: research] research the roads\n- [ ] T26 [procedure: process-decision-conversion] convert `NO_POLLING` again\n- [ ] T27 [procedure: process-decision-conversion] convert `NO_POLLING`, editing its spec\n- [ ] T28 [procedure: process-decision-conversion] convert `NO_POLLING`, its whole feature directory\n- [ ] T29 [procedure: Bad Name] a tag naming no procedure\n- [ ] T30 [procedure: no-such-kind] a tag naming neither a file nor a listed kind\n";

const QUEUE: &str = "T20 fix crates=- files=docs/process/NO_POLLING,specs/9001-x/tasks.md,specs/9001-x/plan.md,specs/9001-x/plan/01-t20.md,specs/9001-x/tasks/,specs/9001-x/plan-done.md,specs/9001-x/tasks-done.md,specs/9001-x/archive/plan/01-t1.md,specs/9001-x/plan-review.json,docs/process/claims-index.json,docs/process/claims-blocks.json,rust/x/src/cites.rs\nT24 fix crates=- files=docs/process/NO_POLLING/why.md,rust/x/src/guard.rs\nT27 fix crates=- files=docs/process/NO_POLLING,specs/9001-x/spec.md\nT28 fix crates=- files=specs/9001-x\n";

// The opening check's refusal of a `files=` path past the conversion's scope, after the path.
const OUT: &str = "is outside docs/process/NO_POLLING/, cites no `PROCESS: NO_POLLING` and is no test file of one that does, now or when it was listed, and is none of the conversion's own records (specs/9001-x/tasks.md, specs/9001-x/plan.md, specs/9001-x/plan-review.json, specs/9001-x/plan-done.md, specs/9001-x/tasks-done.md, specs/9001-x/arbiter.jsonl, specs/9001-x/rulings/, specs/9001-x/plan/, specs/9001-x/tasks/, specs/9001-x/archive/, docs/process/claims-index.json, docs/process/claims-blocks.json, docs/generated/claims-index.json, docs/generated/claims-pages.json, docs/records/claims-section-words.jsonl, docs/records/claims-triage-skips.jsonl)";

// The world's 9001 with the procedure, the decision's directory, a citing file and an uncited one, and the queue.
fn filed(root: &Path) {
    put(
        root,
        "docs/process/procedures/process-decision-conversion.md",
        CONVERSION,
    );
    put(root, "docs/process/NO_POLLING/rule.md", "# rule\n");
    put(
        root,
        "rust/x/src/cites.rs",
        "// PROCESS: `NO_POLLING`, `OTHER`\nfn f() {}\n",
    );
    put(
        root,
        "rust/x/src/guard.rs",
        "// PROCESS: `NO_POLLING_TOO`\nfn g() {}\n",
    );
    put(root, "specs/9001-x/tasks.md", TASKS);
    put(root, "specs/9001-x/queue.txt", QUEUE);
    git(root, &["add", "-A"]);
    git(root, &["commit", "-qm", "the conversion filed"]);
}

fn refused(r: &l7r_gate_core::Reply, task: &str, why: &str) {
    assert_eq!((r.code, r.stdout.as_str()), (2, ""), "{}", r.stderr);
    let head = format!("builder-brief: refused - 9001 {task}'s opening check (procedure process-decision-conversion): {why}. ");
    assert!(r.stderr.starts_with(&head), "{}", r.stderr);
    let first = r.stderr.lines().next().unwrap();
    assert!(l7r_lane_facts::builder_brief::stands(first), "{first}");
    assert!(
        r.stderr
            .contains("so it runs the default: re-file it without the tag"),
        "{}",
        r.stderr
    );
}

// Asserts PROCEDURE_BY_TASK_KIND.own_procedure_named.
#[test]
fn a_conversion_s_brief_carries_its_procedure_and_a_default_task_s_is_unchanged() {
    // Asserts TESTS_WRITTEN_WITH_CODE.run_with_the_code.
    // Asserts TESTS_WRITTEN_WITH_CODE.unseen_fault_shown_first.
    let (dir, root) = world("brief-procedure");
    let mut e = env(&dir);
    e.sched = "the fixture's own order".to_owned();
    e.cap = 2;
    filed(&root);
    let said = past(&words(&["T20", "9001", "fix"]), &root, &e, "");
    assert_eq!(said.code, 0, "{}", said.stderr);
    let out = &said.stdout;
    assert!(out.contains("\nPROCEDURE process-decision-conversion (docs/process/procedures/process-decision-conversion.md, read it whole first; it replaces the plan review): its Opening check (3 items) passed at this brief for `NO_POLLING`, its scope built now - docs/process/NO_POLLING/ and the comments of 1 file (what cites it, their tests) - so read docs/process/process-format.md whole before the first edit; its Working checklist (3 steps, each with its pitfall) is your SHAPE; its Close-out (4 steps) is the session's, after your hand-in.\n"), "{out}");
    assert!(out.contains("\nSTOP POINT (fix, procedure process-decision-conversion): its Working checklist, then hand in; the close-out is the session's - no plan section, `make decide`, plan review or claims step.\n"), "{out}");
    assert!(out.contains("HAND IN last, the checks clean, your one commit: `make builder-done T=T20 F=9001 MSG=\"<subject>\"` [GUARD=\"<why>\"]."), "{out}");
    for gone in [
        "make plan-section",
        "make decide`, the plan review",
        "plan-delta",
        "review CLEAR",
        "SHAPE: ",
    ] {
        assert!(!out.contains(gone), "{gone}: {out}");
    }
    let n = real_length(out, &dir);
    assert!(n < 2000, "{n}");
    // the default: its plan-section, `make decide` and plan-review lines and its own STOP POINT, and none of a procedure's text
    let plain = past(&words(&["T01", "9001", "fix"]), &root, &e, "");
    assert_eq!(plain.code, 0, "{}", plain.stderr);
    let out = &plain.stdout;
    assert!(
        out.contains("Read plan sections by `make plan-section T=T01` only"),
        "{out}"
    );
    assert!(out.contains("STOP POINT (fix): the work as SHAPE says - its tests run with the code, first only for a bug you have not seen happen - then the plan section, `make decide`, the plan review (`make plan-delta F=9001`). No claims step"), "{out}");
    assert!(out.contains(HAND_IN), "{out}");
    // (the fixture's own path names "procedure")
    assert!(
        !out.contains("PROCEDURE") && !out.contains("Working checklist"),
        "{out}"
    );
}

// Asserts PROCEDURE_BY_TASK_KIND.opening_check_first.
// Asserts PROCEDURE_BY_TASK_KIND.one_decision_in_scope.
#[test]
fn the_opening_check_refuses_a_scope_past_one_decision_before_any_tree_is_taken() {
    let (dir, root) = world("brief-procedure-refused");
    let mut e = env(&dir);
    e.sched = "the fixture's own order".to_owned();
    e.cap = 3;
    filed(&root);
    let ask = |t: &str| past(&words(&[t, "9001", "fix"]), &root, &e, "");
    refused(
        &ask("T21"),
        "T21",
        "its line names 2 idents in backticks (`NO_POLLING`, `OTHER_ONE`), not exactly one",
    );
    refused(
        &ask("T22"),
        "T22",
        "its line names 0 idents in backticks (), not exactly one",
    );
    refused(
        &ask("T23"),
        "T23",
        "docs/process/NOT_THERE/ is no directory at the tree's base",
    );
    // a citation of another ident (`NO_POLLING_TOO`) is no citation of this one
    refused(
        &ask("T24"),
        "T24",
        &format!("its queue entry's files= path rust/x/src/guard.rs {OUT}"),
    );
    // of the feature's directory only the conversion's own records, never its spec or the whole
    refused(
        &ask("T27"),
        "T27",
        &format!("its queue entry's files= path specs/9001-x/spec.md {OUT}"),
    );
    refused(
        &ask("T28"),
        "T28",
        &format!("its queue entry's files= path specs/9001-x {OUT}"),
    );
    assert!(pool_of(&root).is_empty());
    drop(dir);
}

// A feature of the new layout has its records listed, in the refusal, where its directory stands, and takes a `files=` path written so.
// Asserts PROCEDURE_BY_TASK_KIND.one_decision_in_scope.
#[test]
fn the_opening_check_lists_the_records_where_the_feature_stands() {
    let (dir, root) = world("brief-procedure-moved");
    let mut e = env(&dir);
    e.sched = "the fixture's own order".to_owned();
    e.cap = 3;
    filed(&root);
    let home = "specs/open/features/9001-x";
    std::fs::create_dir_all(root.join("specs/open/features")).unwrap();
    git(&root, &["mv", "specs/9001-x", home]);
    put(
        &root,
        &format!("{home}/queue.txt"),
        &QUEUE.replace("specs/9001-x", home),
    );
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "the feature moved"]);
    let ask = |t: &str| past(&words(&[t, "9001", "fix"]), &root, &e, "");
    refused(
        &ask("T27"),
        "T27",
        &format!(
            "its queue entry's files= path {home}/spec.md {}",
            OUT.replace("specs/9001-x", home)
        ),
    );
    let taken = ask("T20");
    assert_eq!(taken.code, 0, "{}", taken.stderr);
}

// Asserts PROCEDURE_BY_TASK_KIND.own_procedure_named.
// Asserts PROCEDURE_BY_TASK_KIND.one_procedure_a_brief.
// Asserts PROCEDURE_BY_TASK_KIND.close_out_replaces_review.
#[test]
fn a_tag_with_no_file_runs_the_default_and_a_mixed_bundle_or_another_kind_is_refused() {
    let (dir, root) = world("brief-procedure-kinds");
    let mut e = env(&dir);
    e.sched = "the fixture's own order".to_owned();
    e.cap = 3;
    filed(&root);
    let research = past(&words(&["T25", "9001", "fix"]), &root, &e, "");
    assert_eq!(research.code, 0, "{}", research.stderr);
    assert!(research.stderr.contains("builder-brief: 9001 T25's [procedure: research] has no docs/process/procedures/research.md: it runs the default\n"), "{}", research.stderr);
    assert!(
        research
            .stdout
            .contains("Read plan sections by `make plan-section T=T25` only"),
        "{}",
        research.stdout
    );
    let mixed = past(&words(&["T20,T01", "9001", "fix"]), &root, &e, "");
    assert_eq!(mixed.code, 2, "{}", mixed.stdout);
    assert!(mixed.stderr.starts_with("builder-brief: refused - 9001 T20,T01 mixes procedures (T20 process-decision-conversion, T01 the default): a bundle runs one; brief each alone\n"), "{}", mixed.stderr);
    let led = past(&words(&["T01,T20", "9001", "fix"]), &root, &e, "");
    assert!(led.stderr.starts_with("builder-brief: refused - 9001 T01,T20 mixes procedures (T01 the default, T20 process-decision-conversion): "), "{}", led.stderr);
    let half = past(&words(&["T20", "9001", "build-half"]), &root, &e, "");
    assert_eq!(half.code, 2, "{}", half.stdout);
    assert!(half.stderr.starts_with("builder-brief: refused - 9001 T20 runs procedure process-decision-conversion, which replaces the plan review: brief it KIND=fix\n  make builder-brief T=T20 F=9001 KIND=fix\n"), "{}", half.stderr);
    // each is one no time clears, told by its first line
    for r in [&mixed, &half] {
        let first = r.stderr.lines().next().unwrap();
        assert!(l7r_lane_facts::builder_brief::stands(first), "{first}");
    }
    // a procedure file missing one of its three parts is refused by the shared reader, naming its headings
    put(
        &root,
        "docs/process/procedures/process-decision-conversion.md",
        "# x\n\n## Opening check\n\n- a\n\n## Close-out\n\n- b\n",
    );
    let broken = past(&words(&["T20", "9001", "fix"]), &root, &e, "");
    assert_eq!(broken.code, 2, "{}", broken.stdout);
    assert!(broken.stderr.starts_with("builder-brief: refused - docs/process/procedures/process-decision-conversion.md: its `## ` headings are Opening check, Close-out, not the three parts in order: Opening check, Working checklist, Close-out\n"), "{}", broken.stderr);
    // only T25, briefed on the default, holds a tree
    let held: Vec<Vec<String>> = pool_of(&root).into_iter().map(|t| t.tasks).collect();
    assert_eq!(held, vec![vec!["T25".to_owned()]]);
    // a procedure naming no replacing close-out keeps the plan review: its line beside the default's
    put(&root, "docs/process/procedures/research.md", "# r\n\n## Opening check\n\nreplaces: nothing\n\n- the question\n\n## Working checklist\n\n- a pass\n- a note\n\n## Close-out\n\n- the checks\n");
    let kept = past(&words(&["T25", "9001", "fix"]), &root, &e, "");
    assert_eq!(kept.code, 0, "{}", kept.stderr);
    assert!(kept.stdout.contains("Read plan sections by `make plan-section T=T25` only, never grep, sed or Read plan.md or plan-done.md.\nPROCEDURE research (docs/process/procedures/research.md, read it whole first): it keeps the plan review as its opening check; its Working checklist (2 steps) is yours; its Close-out (1 step) is the session's.\n"), "{}", kept.stdout);
    assert!(
        kept.stdout
            .contains("then the plan section, `make decide`, the plan review"),
        "{}",
        kept.stdout
    );
    drop(dir);
}

// At `staged` the procedure, the decision's directory and the cited files are read where the task's line is, on `staging`.
// Asserts PROCEDURE_BY_TASK_KIND.one_decision_in_scope.
#[test]
fn at_staged_the_procedure_and_its_scope_are_read_on_staging() {
    let (dir, root) = world("brief-procedure-staged");
    let mut e = env(&dir);
    e.sched = "the fixture's own order".to_owned();
    e.cap = 2;
    e.staged = true;
    git(&root, &["update-ref", "refs/heads/develop", "HEAD"]);
    filed(&root);
    git(&root, &["update-ref", super::super::STAGING, "HEAD"]);
    git(&root, &["rm", "-rq", "docs/process", "rust/x"]);
    git(&root, &["commit", "-qm", "the clone's own files lack them"]);
    let said = past(&words(&["T20", "9001", "fix"]), &root, &e, "");
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert!(
        said.stdout
            .contains("\nPROCEDURE process-decision-conversion ("),
        "{}",
        said.stdout
    );
    let refused_ = past(&words(&["T23", "9001", "fix"]), &root, &e, "");
    refused(
        &refused_,
        "T23",
        "docs/process/NOT_THERE/ is no directory at the tree's base",
    );
    drop(dir);
}

// A lane repair's brief of a tagged task carries the procedure as its first brief does, its opening check not run again: a repair
// mends the task's own handed-in change, whose scope its first brief checked, and that change may have un-cited the very files its
// queue entry names.
// Asserts PROCEDURE_BY_TASK_KIND.opening_check_first.
#[test]
fn a_repair_of_a_conversion_carries_its_procedure() {
    let (dir, root) = world("brief-procedure-repair");
    let mut e = env(&dir);
    e.cap = 3;
    filed(&root);
    put(
        &super::common_of(&root),
        "l7r-lane/repairs.jsonl",
        "{\"repair\": \"r5\", \"feature\": \"9001-x\", \"tasks\": [\"T20\"], \"kind\": \"fix\", \"batch\": \"9001-0\", \"why\": \"red\", \"units\": [], \"attempt\": \"/l/a.log\"}\n{\"repair\": \"r6\", \"feature\": \"9001-x\", \"tasks\": [\"T23\"], \"kind\": \"fix\", \"batch\": \"9001-0\", \"why\": \"red\", \"units\": [], \"attempt\": \"/l/a.log\"}\n{\"repair\": \"r7\", \"feature\": \"9001-x\", \"tasks\": [\"T24\"], \"kind\": \"integrate\", \"batch\": \"9001-0\", \"why\": \"red\", \"units\": [], \"attempt\": \"/l/a.log\"}\n",
    );
    put(
        &super::common_of(&root),
        "l7r-lane/lane.jsonl",
        &format!("{{\"utc\": \"2026-11-30T06:40:00Z\", \"event\": \"eject\", \"batch\": \"9001-0\", \"change\": \"{}\", \"repair\": \"r5\"}}\n{{\"utc\": \"2026-11-30T06:40:00Z\", \"event\": \"eject\", \"batch\": \"9001-0\", \"change\": \"{}\", \"repair\": \"r6\"}}\n{{\"utc\": \"2026-11-30T06:40:00Z\", \"event\": \"eject\", \"batch\": \"9001-0\", \"change\": \"{}\", \"repair\": \"r7\"}}\n", "1".repeat(40), "2".repeat(40), "3".repeat(40)),
    );
    let ask = |t: &str, r: &str| {
        run(
            &words(&[t, "9001", "fix", "", "", "", "", "", "", r]),
            &root,
            &e,
            "",
        )
    };
    let said = ask("T20", "r5");
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert!(
        said.stdout
            .contains("\nPROCEDURE process-decision-conversion ("),
        "{}",
        said.stdout
    );
    assert!(
        said.stdout
            .contains("\nSTOP POINT (fix, procedure process-decision-conversion): "),
        "{}",
        said.stdout
    );
    assert!(
        !said.stdout.contains("make plan-section"),
        "{}",
        said.stdout
    );
    let n = real_length(&said.stdout, &dir);
    assert!(n < 2000, "{n}");
    // a repair's opening check is not run again
    let said = ask("T24", "r7");
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert!(said.stdout.contains("\nPROCEDURE process-decision-conversion (docs/process/procedures/process-decision-conversion.md, read it whole first; it replaces the plan review): its Opening check (3 items) passed at the task's first brief, not run again at a repair's; its Working checklist (3 steps, each with its pitfall) is your SHAPE;"), "{}", said.stdout);
    let said = ask("T23", "r6");
    assert_eq!(said.code, 0, "{}", said.stderr);
    drop(dir);
}

// A batch's fix-up whose tasks run a procedure names it and its tasks, under the block's cap; a task of another feature with no
// spec here and one whose tag has no file add nothing.
// Asserts PROCEDURE_BY_TASK_KIND.opening_check_first.
#[test]
fn a_fix_up_of_a_batch_holding_a_conversion_names_its_procedure() {
    let (dir, root) = world("brief-procedure-fixup");
    let e = env(&dir);
    filed(&root);
    let tree_of = git(&root, &["rev-parse", "HEAD^{tree}"]);
    let base = git(
        &root,
        &["commit-tree", &tree_of, "-p", "HEAD", "-m", "as carried"],
    );
    let at = "refs/l7r/batch/9001-1";
    git(&root, &["update-ref", at, &base]);
    let common = super::common_of(&root);
    put(
        &common,
        "l7r-lane/repairs.jsonl",
        "{\"repair\": \"r1\", \"feature\": \"9001-x\", \"tasks\": [\"9001:T20\", \"9001:T25\"], \"kind\": \"fixup\", \"ejected\": [], \"batch\": \"9001-1\", \"why\": \"fixup\", \"units\": [\"rust/x lint\"], \"attempt\": \"/l/9001-1-1.log\"}\n",
    );
    put(
        &common,
        "l7r-lane/lane.jsonl",
        &format!("{{\"event\": \"batch\", \"batch\": \"9001-1\", \"changes\": [\"aaa\"]}}\n{{\"event\": \"fixup\", \"batch\": \"9001-1\", \"n\": 1, \"repair\": \"r1\", \"base\": \"{base}\", \"ref\": \"{at}\", \"carried\": [\"aaa\"]}}\n"),
    );
    let tasks = "9001:T20,9001:T25";
    let a = [tasks, "9001", "fixup", "", "", "rust/x", "", "", "", "r1"];
    let r = past(&words(&a), &root, &e, "");
    assert_eq!(r.code, 0, "{}", r.stderr);
    assert!(
        r.stdout
            .contains("\nPROCEDURE process-decision-conversion: 9001:T20.\n"),
        "{}",
        r.stdout
    );
    assert!(!r.stdout.contains("PROCEDURE research"), "{}", r.stdout);
    let n = real_length(&r.stdout, &dir);
    assert!(n < 2000, "{n}");
    // a task of another feature with no spec here, and an untagged one, add nothing
    let none =
        super::super::procedure::fixup_line(&root, false, "9001", &words(&["9002:T07", "T01"]));
    assert_eq!(none, "");
    // two tasks running one procedure share its one line, in the batch's order
    let both = super::super::procedure::fixup_line(
        &root,
        false,
        "9001",
        &words(&["T26", "9001:T20", "T25"]),
    );
    assert_eq!(
        both,
        "PROCEDURE process-decision-conversion: T26,9001:T20.\n"
    );
    drop(dir);
}

// The brief reads the tag and the file by `l7r_records::procedure`, the one reader `make task-add` and `make quick` read them by,
// so a tag not written as a name, a name with neither a file nor a place among the listed kinds, and a file `make quick` refuses
// (here, no `replaces:` line) are refused at the brief, before any tree is taken, and never run as the default.
// Asserts PROCEDURE_BY_TASK_KIND.own_procedure_named.
#[test]
fn the_brief_reads_the_tag_and_the_file_by_the_shared_reader() {
    let (dir, root) = world("brief-procedure-shared");
    let mut e = env(&dir);
    e.sched = "the fixture's own order".to_owned();
    e.cap = 3;
    filed(&root);
    let ask = |t: &str| past(&words(&[t, "9001", "fix"]), &root, &e, "");
    let bad = ask("T29");
    assert_eq!((bad.code, bad.stdout.as_str()), (2, ""), "{}", bad.stderr);
    assert!(bad.stderr.starts_with("builder-brief: refused - 9001 T29's procedure tag: `Bad Name` is no procedure name (lowercase letters, digits and hyphens): re-file it naming a procedure, or without the tag to run the default\n"), "{}", bad.stderr);
    let unknown = ask("T30");
    assert_eq!(
        (unknown.code, unknown.stdout.as_str()),
        (2, ""),
        "{}",
        unknown.stderr
    );
    assert!(unknown.stderr.starts_with("builder-brief: refused - 9001 T30's procedure tag: `no-such-kind` has no procedure file (docs/process/procedures/no-such-kind.md) and is none of the kinds that run the default until theirs is written (research, implementation, tooling, documentation): re-file it naming a procedure, or without the tag to run the default\n"), "{}", unknown.stderr);
    put(&root, "docs/process/procedures/research.md", "# r\n\n## Opening check\n\n- the question\n\n## Working checklist\n\n- a pass\n\n## Close-out\n\n- the checks\n");
    let unsaid = ask("T25");
    assert_eq!(
        (unsaid.code, unsaid.stdout.as_str()),
        (2, ""),
        "{}",
        unsaid.stderr
    );
    assert!(unsaid.stderr.starts_with("builder-brief: refused - docs/process/procedures/research.md: no `replaces:` line under `## Opening check`: write `replaces: plan review` or `replaces: nothing`\n"), "{}", unsaid.stderr);
    assert!(pool_of(&root).is_empty());
    drop(dir);
}

// A task on an ident already converted (its directory holding `CLAUDE.md` and `why.md`, no `decision.md`) is refused until a
// passing process-format verdict is saved beside one of its bundles, or its close-out would judge the earlier conversion's text
// beside the citations. A first conversion (the old layout), a later brief of the same task (its source notes written) and a lane
// repair are not held to it.
// Asserts DECISION_FILES_HELD_TO_FORMAT.format_before_citations.
#[test]
fn a_citation_task_on_an_ident_with_no_passing_process_format_verdict_is_refused() {
    let (dir, root) = world("brief-procedure-format-first");
    let mut e = env(&dir);
    e.sched = "the fixture's own order".to_owned();
    e.cap = 3;
    filed(&root);
    converted(&root);
    let common = super::common_of(&root);
    let ask = || past(&words(&["T20", "9001", "fix"]), &root, &e, "");
    let held = |r: &l7r_gate_core::Reply| {
        assert_eq!((r.code, r.stdout.as_str()), (2, ""), "{}", r.stderr);
        assert_eq!(r.stderr, format!("builder-brief: refused - 9001 T20's opening check (procedure process-decision-conversion): `NO_POLLING` is converted (docs/process/NO_POLLING/ holds CLAUDE.md and why.md) and no process-format run on it has passed, so its close-out would judge the earlier conversion's text with the citations (485 T44). Run process-format first: make process-format-bundle IDENTS=NO_POLLING, one process-format dispatch on its bundle, its BROKEN findings fixed and the run repeated under its stopping rule; save the passing reply (or a third run's whose every finding is new ground, its fix committed, or the round arbiter's ruling on the format trigger) beside that bundle as {}/l7r-process-format/<run>/NO_POLLING-verdict.md, then brief T20 again\n", common.display()));
    };
    // no bundle at all
    held(&ask());
    // a bundle with no verdict, a verdict with a finding, and a passing verdict on another ident are no pass
    put(
        &common,
        "l7r-process-format/20261215T100000Z/NO_POLLING.md",
        "BUNDLE: x\n",
    );
    held(&ask());
    put(
        &common,
        "l7r-process-format/20261215T100000Z/NO_POLLING-verdict.md",
        "BUNDLE: x\nprocess-format: NO_POLLING - 1 finding(s)\nhistory_sourced: BROKEN\n",
    );
    held(&ask());
    put(
        &common,
        "l7r-process-format/20261215T100000Z/NO_POLLING-verdict.md",
        "BUNDLE: x\nprocess-format: NO_POLLING - 0 finding(s)\nhistory_sourced: BROKEN\n",
    );
    held(&ask());
    put(
        &common,
        "l7r-process-format/20261215T110000Z/OTHER.md",
        "BUNDLE: x\n",
    );
    put(
        &common,
        "l7r-process-format/20261215T110000Z/OTHER-verdict.md",
        "BUNDLE: x\nprocess-format: OTHER - 0 finding(s)\n",
    );
    held(&ask());
    // a passing verdict beside no bundle of the ident is none
    put(
        &common,
        "l7r-process-format/20261215T110000Z/NO_POLLING-verdict.md",
        "BUNDLE: x\nprocess-format: NO_POLLING - 0 finding(s)\n",
    );
    held(&ask());
    assert!(pool_of(&root).is_empty());
    // a later brief of the same task (a fix round, its source notes written) is not held to it
    put(&common, "l7r-handoffs/9001-T20-sources.md", "- a source\n");
    let later = ask();
    assert_eq!(later.code, 0, "{}", later.stderr);
    drop(dir);
    for (at, verdict) in [
        (
            "20261215T120000Z",
            "BUNDLE: x\nprocess-format: NO_POLLING - 0 finding(s)\nhistory_sourced: HOLDS\n",
        ),
        (
            "20261215T130000Z",
            "{\"ruling\": \"accept\", \"why\": \"old text\"}\n",
        ),
    ] {
        let (dir, root) = world("brief-procedure-format-passed");
        let mut e = env(&dir);
        e.sched = "the fixture's own order".to_owned();
        e.cap = 3;
        filed(&root);
        converted(&root);
        let common = super::common_of(&root);
        put(
            &common,
            &format!("l7r-process-format/{at}/NO_POLLING.md"),
            "BUNDLE: x\n",
        );
        put(
            &common,
            &format!("l7r-process-format/{at}/NO_POLLING-verdict.md"),
            verdict,
        );
        let said = past(&words(&["T20", "9001", "fix"]), &root, &e, "");
        assert_eq!(said.code, 0, "{}", said.stderr);
        assert!(
            said.stdout
                .contains("\nPROCEDURE process-decision-conversion ("),
            "{}",
            said.stdout
        );
        drop(dir);
    }
}

// The close-out cycle saves each process-format run's verdict under `l7r-close-out/`, not beside the bundle, so the format-first
// check must find a passing one there. A passing reply there for the ident passes; one counting a finding, one ruling a rule
// BROKEN, one on another ident, and a round arbiter's ruling (saved there naming no ident) are no pass.
// Asserts DECISION_FILES_HELD_TO_FORMAT.format_before_citations.
#[test]
fn a_passing_close_out_verdict_under_l7r_close_out_passes_the_format_first_check() {
    let (dir, root) = world("brief-procedure-format-close-out");
    let mut e = env(&dir);
    e.sched = "the fixture's own order".to_owned();
    e.cap = 3;
    filed(&root);
    converted(&root);
    let common = super::common_of(&root);
    let ask = || past(&words(&["T20", "9001", "fix"]), &root, &e, "");
    let held = |r: &l7r_gate_core::Reply| {
        assert_eq!((r.code, r.stdout.as_str()), (2, ""), "{}", r.stderr);
        assert!(
            r.stderr.contains("no process-format run on it has passed"),
            "{}",
            r.stderr
        );
    };
    held(&ask());
    for (file, text) in [
        (
            "485-T39-format1.md",
            "BUNDLE: x\nprocess-format: NO_POLLING - 1 finding(s)\n",
        ),
        (
            "485-T39-format2.md",
            "process-format: NO_POLLING - 0 finding(s)\nhistory_sourced: BROKEN\n",
        ),
        (
            "485-T40-format1.md",
            "process-format: OTHER - 0 finding(s)\n",
        ),
        (
            "485-T39-arbiter.md",
            "{\"ruling\": \"accept\", \"why\": \"old text\"}\n",
        ),
    ] {
        put(&common, &format!("l7r-close-out/{file}"), text);
        held(&ask());
    }
    assert!(pool_of(&root).is_empty());
    put(
        &common,
        "l7r-close-out/485-T39-format3.md",
        "BUNDLE: x\nprocess-format: NO_POLLING - 0 finding(s)\nhistory_sourced: HOLDS\n",
    );
    let said = ask();
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert!(
        said.stdout
            .contains("\nPROCEDURE process-decision-conversion ("),
        "{}",
        said.stdout
    );
    drop(dir);
}

// The stopping rule ends a third run whose findings all fall on text a fix wrote or a file new to the bundle by fixing them with no
// further run (`new_ground_fixed`), so no 0-finding reply is ever written for it. Such a verdict, saved beside its bundle or by the
// close-out, passes once each finding's file has a commit written after the bundle; a fix uncommitted or on another file, a finding
// on text an earlier run saw, a second run's and one not on the newest bundle do not.
// Asserts DECISION_FILES_HELD_TO_FORMAT.format_before_citations.
#[test]
fn a_third_run_s_new_ground_findings_pass_once_their_fix_is_committed() {
    let (dir, root) = world("brief-procedure-format-new-ground");
    let mut e = env(&dir);
    e.sched = "the fixture's own order".to_owned();
    e.cap = 3;
    filed(&root);
    converted(&root);
    let common = super::common_of(&root);
    let why = "docs/process/NO_POLLING/why.md";
    let bundled = |run: &str, text: &str| {
        let body = format!("BUNDLE: x\n\n### {why}\n\n````text\n{text}\n````\n");
        put(
            &common,
            &format!("l7r-process-format/{run}/NO_POLLING.md"),
            &body,
        );
    };
    let verdict = |run: &str, words: &str| {
        let bundle = common.join(format!("l7r-process-format/{run}/NO_POLLING.md"));
        format!("BUNDLE: {}\nprocess-format: NO_POLLING - 1 finding(s)\nterse_card: HOLDS\ndecisions_weighed: BROKEN\nAT: {why}, line 2\nWORDS: \"{words}\"\nWHY: w\nFIX: f\n", bundle.display())
    };
    let beside = |run: &str, text: &str| {
        put(
            &common,
            &format!("l7r-process-format/{run}/NO_POLLING-verdict.md"),
            text,
        );
    };
    let commit = |rel: &str, text: &str, date: &str| {
        put(&root, rel, text);
        git(&root, &["add", "-A"]);
        git(&root, &["commit", "-qm", "a format fix", "--date", date]);
    };
    let ask = || past(&words(&["T20", "9001", "fix"]), &root, &e, "");
    let held = |case: &str| {
        let r = ask();
        assert_eq!(r.code, 2, "{case}: {}", r.stdout);
        assert!(
            r.stderr.contains("no process-format run on it has passed"),
            "{case}: {}",
            r.stderr
        );
    };
    let (first, second, third) = ("20990101T000000Z", "20990102T000000Z", "20990103T000000Z");
    bundled(first, "# why");
    beside(first, &verdict(first, "# why"));
    bundled(second, "# why");
    beside(second, &verdict(second, "A fix wrote this."));
    commit(why, "# why\nSettled.\n", "2099-01-02T12:00:00Z");
    held("a second run's, its fix committed");
    bundled(third, "# why\nA fix wrote this.");
    beside(third, &verdict(third, "A fix wrote this."));
    held("the fix before the bundle alone");
    commit(
        "docs/process/NO_POLLING/CLAUDE.md",
        "# card again\n",
        "2099-01-03T12:00:00Z",
    );
    held("a later commit on another file");
    put(&root, why, "# why\nSettled, uncommitted.\n");
    held("the fix uncommitted");
    commit(why, "# why\nSettled again.\n", "2099-01-03T12:00:00Z");
    beside(third, &verdict(third, "# why"));
    held("a finding on text an earlier run saw");
    bundled("20990104T000000Z", "# why");
    beside(third, &verdict(third, "A fix wrote this."));
    beside("20990104T000000Z", &verdict("20990104T000000Z", "# why"));
    held("a newer bundle judged");
    std::fs::remove_dir_all(common.join("l7r-process-format/20990104T000000Z")).unwrap();
    // a run directory whose name is no UTC time dates no fix
    bundled("by-hand", "# why\nA fix wrote this.");
    beside("by-hand", &verdict("by-hand", "Another fix."));
    held("a run with no time");
    std::fs::remove_dir_all(common.join("l7r-process-format/by-hand")).unwrap();
    // a bundle with no verdict is a run only where a session's agent was sent on it
    let later = "20990105T000000Z";
    bundled(later, "# why");
    let agent = e.config.join("projects/p/s/subagents");
    put(
        &agent,
        "agent-1.meta.json",
        "{\"agentType\": \"process-format\"}",
    );
    let path = format!("l7r-process-format/{later}/NO_POLLING.md");
    let first_line = serde_json::json!({"message": {"content": format!("judge {path}")}});
    put(&agent, "agent-1.jsonl", &format!("{first_line}\n"));
    // written after its bundle, as an agent's file is: one older than every unjudged bundle is passed over unopened
    let year_2100 = std::time::UNIX_EPOCH + std::time::Duration::from_secs(4_102_444_800);
    std::fs::File::options()
        .write(true)
        .open(agent.join("agent-1.meta.json"))
        .and_then(|f| f.set_modified(year_2100))
        .unwrap();
    held("a newer bundle an agent was sent on");
    std::fs::remove_dir_all(&agent).unwrap();
    assert!(pool_of(&root).is_empty());
    // the close-out's copy passes as the one beside the bundle does
    let saved = common.join(format!("l7r-process-format/{third}/NO_POLLING-verdict.md"));
    std::fs::remove_file(&saved).unwrap();
    held("its verdict saved nowhere");
    put(
        &common,
        "l7r-close-out/485-T39-format3.md",
        &verdict(third, "A fix wrote this."),
    );
    let closed = ask();
    assert_eq!(closed.code, 0, "{}", closed.stderr);
    drop(dir);
}

// The world's `NO_POLLING` in the new layout: `CLAUDE.md` and `why.md`, committed.
fn converted(root: &Path) {
    put(root, "docs/process/NO_POLLING/CLAUDE.md", "# card\n");
    put(root, "docs/process/NO_POLLING/why.md", "# why\n");
    git(root, &["add", "-A"]);
    git(root, &["commit", "-qm", "the decision converted"]);
}

// A verdict-apply step is no task - the close-out cycle dispatches the `verdict-apply` agent on a format verdict - and `make
// task-add` refuses filing one, but its tag can be written on a line by hand. The brief refuses such a line before any tree is
// taken, naming the agent's dispatch, alone or in a bundle, whether or not its file stands at the tree's base.
// Asserts CLOSE_OUT_RUN_BY_SCRIPT.text_fix_applied.
#[test]
fn a_verdict_apply_line_is_refused_as_no_builder_s_task() {
    let (dir, root) = world("brief-procedure-apply");
    let mut e = env(&dir);
    e.sched = "the fixture's own order".to_owned();
    e.cap = 3;
    filed(&root);
    let tasks =
        format!("{TASKS}- [ ] T31 [procedure: verdict-apply] apply the format verdict by hand\n");
    put(&root, "specs/9001-x/tasks.md", &tasks);
    git(&root, &["commit", "-qam", "a verdict-apply line by hand"]);
    let why = "procedure verdict-apply is no task's: the close-out cycle dispatches the verdict-apply agent on a process-format verdict (docs/process/procedures/verdict-apply.md), nothing filed or briefed";
    let ask = |t: &str| past(&words(&[t, "9001", "fix"]), &root, &e, "");
    for t in ["T31", "T01,T31"] {
        let r = ask(t);
        assert_eq!((r.code, r.stdout.as_str()), (2, ""), "{}", r.stderr);
        assert!(r.stderr.starts_with(&format!("builder-brief: refused - 9001 T31's procedure tag: {why}; re-file a fix the step sets aside without the tag\n")), "{}", r.stderr);
    }
    // its file standing at the base changes nothing: the line is still no builder's
    put(
        &root,
        "docs/process/procedures/verdict-apply.md",
        "## Opening check\n\nreplaces: plan review\n\n- a\n\n## Working checklist\n\n- b\n\n## Close-out\n\n- make procedure-close\n",
    );
    let r = ask("T31");
    assert_eq!((r.code, r.stdout.as_str()), (2, ""), "{}", r.stderr);
    assert!(r.stderr.contains(why), "{}", r.stderr);
    assert!(pool_of(&root).is_empty());
    drop(dir);
}

// The conversion's scope is built when the brief is asked for, from what cites the ident then, and not taken from its queue entry's
// `files=`, a list written at filing that a later change makes stale: a path in the scope when it was listed and no longer is said
// and held to nothing, one never in it refused, and an entry with no `files=`, or none at all, briefed.
// Asserts PROCEDURE_BY_TASK_KIND.one_decision_in_scope.
#[test]
fn a_conversion_s_scope_is_built_at_its_brief_whatever_its_queue_entry_lists() {
    let (dir, root) = world("brief-procedure-scope");
    let mut e = env(&dir);
    e.sched = "the fixture's own order".to_owned();
    e.cap = 3;
    put(&root, "rust/x/src/was.rs", "// PROCESS: NO_POLLING\n");
    put(&root, "rust/x/src/was/tests.rs", "#[test]\nfn w() {}\n");
    filed(&root);
    let queue = QUEUE.replace("rust/x/src/guard.rs\n", "rust/x/src/was/tests.rs\n");
    put(&root, "specs/9001-x/queue.txt", &queue);
    git(&root, &["add", "-A"]);
    git(
        &root,
        &["commit", "-qm", "T24 queued with a citing file's tests"],
    );
    put(&root, "rust/x/src/was.rs", "fn w() {}\n");
    put(&root, "rust/x/src/cites/tests.rs", "#[test]\nfn t() {}\n");
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "the citation gone"]);
    let ask = |t: &str| past(&words(&[t, "9001", "fix"]), &root, &e, "");
    let said = ask("T24");
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert!(said.stdout.contains(" passed at this brief for `NO_POLLING`, its scope built now - docs/process/NO_POLLING/ and the comments of 2 files (what cites it, their tests) - so read docs/process/process-format.md whole before the first edit; "), "{}", said.stdout);
    assert!(said.stderr.contains("builder-brief: 9001 T24's queue entry lists rust/x/src/was/tests.rs, in `NO_POLLING`'s scope when it was listed and no longer: a change there is not this conversion's\n"), "{}", said.stderr);
    // a history search that gives no answer is said, never taken as a path the scope had not held
    let common = l7r_base::layout::common_dir(&root).unwrap();
    let lock = common.join(l7r_gate_core::word_origin::LOCK);
    std::fs::remove_file(&lock).unwrap();
    std::fs::create_dir(&lock).unwrap();
    let said = ask("T24");
    assert_ne!(said.code, 0);
    assert!(
        said.stderr.contains(
            "rust/x/src/was/tests.rs was once in `NO_POLLING`'s scope is not known: the lock "
        ),
        "{}",
        said.stderr
    );
    std::fs::remove_dir(&lock).unwrap();
    // its records and its citing file alone: nothing to say
    let said = ask("T20");
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert!(
        !said.stderr.contains("queue entry lists"),
        "{}",
        said.stderr
    );
    // no entry at all
    let said = ask("T26");
    assert_eq!(said.code, 0, "{}", said.stderr);
    drop(dir);
}

// A close-out's brief hands its builder the workflow's args and its own record step; its opening check refuses a line naming no
// conversion, a conversion closed already or being closed in a paperwork tree, and two close-outs in one tree, before any is taken.
// Asserts PROCEDURE_BY_TASK_KIND.opening_check_first.
#[test]
fn a_close_out_s_brief_carries_the_workflow_s_args() {
    let (dir, root) = world("brief-procedure-closing");
    let mut e = env(&dir);
    e.sched = "the fixture's own order".to_owned();
    e.cap = 2;
    filed(&root);
    let own = |t: &str| l7r_records::procedure::close_out::title("9001", t, "NO_POLLING");
    let tasks = format!(
        "{TASKS}- [ ] T40 {}\n- [ ] T41 {}\n- [ ] T42 [procedure: close-out] close `NO_POLLING` out\n",
        own("T20"),
        own("T99")
    );
    put(&root, "specs/9001-x/tasks.md", &tasks);
    put(&root, "docs/process/procedures/close-out.md", CONVERSION);
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "the close-outs filed"]);
    let common = l7r_base::layout::common_dir(&root).unwrap();
    let log = common.join(l7r_base::names::POOL_LOG);
    let was = std::fs::read_to_string(&log).unwrap_or_default();
    let brief = "{\"utc\":\"2026-12-22T05:00:00Z\",\"event\":\"brief\",\"detail\":\"9001 T20\"}\n";
    std::fs::write(&log, was + brief).unwrap();
    let ask = |t: &str| past(&words(&[t, "9001", "fix"]), &root, &e, "");
    for (tasks, why) in [
        ("T41", "9001 T99 is no open task: closed out already"),
        ("T42", "T42's line names no one conversion"),
        (
            "T40,T41",
            "a close-out is briefed alone, one conversion a tree",
        ),
    ] {
        let r = ask(tasks);
        assert!(
            r.code == 2 && r.stderr.contains(why),
            "{tasks}: {}",
            r.stderr
        );
    }
    let script = common.join("worktrees/paperwork-close-out-9001-T20");
    std::fs::create_dir_all(&script).unwrap();
    let r = ask("T40");
    assert!(
        r.stderr
            .contains("9001 T20 is being closed out in paperwork-close-out-9001-T20"),
        "{}",
        r.stderr
    );
    std::fs::remove_dir(&script).unwrap();
    let said = ask("T40");
    assert_eq!(said.code, 0, "{}", said.stderr);
    let out = &said.stdout;
    let args = "args {\"tree\": \"<your TREE>\", \"feature\": \"9001\", \"task\": \"T20\", \"ident\": \"NO_POLLING\", \"procedure\": \"process-decision-conversion\", \"brief_at\": \"2026-12-22T05:00:00Z\", \"as\": \"T40\"}";
    assert!(out.contains(args), "{out}");
    assert!(
        out.contains("is yours, your hand-in its last") && !out.contains("the session's"),
        "{out}"
    );
}
