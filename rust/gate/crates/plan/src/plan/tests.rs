// The plan gate's command line, and what the other test modules share.

use karo_gate_core::ci::fixtures::{plan_files, task_files};
use std::path::{Path, PathBuf};

use karo_os::tempdir::Held;
use serde_json::{json, Value};

use super::answer;
use super::sections::digest;
use crate::checks::scratch;

pub(super) const PLAN: &str = "# plan\n\n**P1 - a decision.**\n";
pub(super) const TASKS: &str = "# Tasks\n\n- [ ] T01 plan review\n- [ ] T02 build it\n";
pub(super) const PLAN_TASKS: &str = "# plan\n\n**D1 - a decision.** Each tub by a door.\n\n## T05 the bath (amendment 1)\n\n- the bath 10 x 8 ft (GUESS)\n\n## T06 the wells\n\n- a well by the kitchen\n";

pub(super) fn narrow_bad() -> Value {
    json!({"id": "P1", "summary": "a cutoff", "class": "narrowing", "ruling": "NOT LEGITIMATE", "why": "w", "harm": "a wrong map ships"})
}

pub(super) fn narrow_ok() -> Value {
    json!({"id": "P1", "summary": "a cutoff", "class": "narrowing", "ruling": "LEGITIMATE", "why": "w"})
}

pub(super) fn within() -> Value {
    json!({"id": "P2", "summary": "a module", "class": "within", "why": "w"})
}

// The guard census of these tests, never the live one: the test process's own guard log.
pub(super) fn quiet_census() -> PathBuf {
    karo_os::log::quiet();
    karo_os::log::dir()
}

pub(super) fn feature_at(
    root: &Path,
    plan: Option<&str>,
    review: Option<&Value>,
    name: &str,
) -> PathBuf {
    quiet_census();
    let dir = root.join("specs/open/features").join(name);
    std::fs::create_dir_all(&dir).unwrap();
    task_files(&dir, TASKS);
    std::fs::write(
        dir.join("request.md"),
        "# the request\n\n> the GM's words\n",
    )
    .unwrap();
    if let Some(text) = plan {
        plan_files(&dir, text);
    }
    if let Some(value) = review {
        karo_records::features::testkit::review(&dir, value.to_string());
    }
    dir
}

pub(super) fn feature(plan: Option<&str>, review: Option<&Value>) -> Held<PathBuf> {
    let root = scratch("plan");
    let dir = feature_at(&root, plan, review, "243-x");
    root.hold(dir)
}

pub(super) fn current(decisions: &[Value], verdict: &str, plan: &str) -> Value {
    json!({"plan_sha256": digest(plan.as_bytes()), "decisions": decisions, "verdict": verdict})
}

// `git -C root <args>` asked of the git in memory (`karo_os::testkit::git`), `init` making the repository: no process is started for a
// fixture, nor for what the code under test asks of it through `karo_os::spawn`.
pub(super) fn git(root: &Path, args: &[&str]) -> String {
    let said = karo_os::testkit::git::run(&root.to_string_lossy(), args);
    assert!(said.ok(), "git {args:?}: {}", said.err);
    said.out.trim().to_owned()
}

pub(super) fn repo() -> karo_os::tempdir::TempDir {
    repo_at("builder")
}

// A repository whose clone record sets the review tier to `tier`; `repo()` is the builder's.
pub(super) fn repo_at(tier: &str) -> karo_os::tempdir::TempDir {
    let root = scratch("plan-repo");
    git(&root, &["init", "-q", "-b", "main"]);
    // every rule judged, whatever a test's tasks are numbered
    let record =
        serde_json::json!({"review-tier": {"state": tier}, "rule-judged-one-in": {"state": "1"}});
    karo_os::testkit::knobs::write(&root, &record.to_string());
    root
}

pub(super) fn run(root: &Path, words: &[&str]) -> crate::Reply {
    run_with(root, words, "")
}

// `run` with `DEFER_FORM_OK` set to `why` in the environment the command reads; no process variable is set, since the tests share one
// process.
pub(super) fn run_deferred(root: &Path, words: &[&str], why: &str) -> crate::Reply {
    quiet_census();
    let owned: Vec<String> = words.iter().map(|s| (*s).to_owned()).collect();
    let why = why.to_owned();
    answer(
        &owned,
        root,
        &root.join("bundles"),
        &mut "".as_bytes(),
        &move |k| (k == "DEFER_FORM_OK").then(|| why.clone()),
    )
}

fn run_with(root: &Path, words: &[&str], stdin: &str) -> crate::Reply {
    quiet_census();
    let owned: Vec<String> = words.iter().map(|s| (*s).to_owned()).collect();
    answer(
        &owned,
        root,
        &root.join("bundles"),
        &mut stdin.as_bytes(),
        &|_| None,
    )
}

pub(super) fn write_json(dir: &Path, name: &str, value: &Value) -> String {
    let path = dir.join(name);
    std::fs::write(&path, value.to_string()).unwrap();
    path.display().to_string()
}

mod bundle;
mod checklist;
mod cited;
mod mention;
mod parse;
mod parts;
mod questions;
mod shared;
mod show;
mod stub;
mod tier;
mod withdrawn;

#[test]
fn the_record_verbs_resolve_a_feature_and_report() {
    let dir = feature(Some(PLAN), None);
    let root = dir.parent().unwrap().parent().unwrap().to_owned();
    let src = write_json(&root, "review.json", &current(&[within()], "CLEAR", PLAN));
    let spec = dir.display().to_string();
    let declined = run(&root, &["record", &spec, &src, "--as", "main"]);
    assert_eq!(declined.code, 2);
    assert!(declined.stderr.contains("declined"));
    assert_eq!(
        run(
            &root,
            &["record", "specs/nope", &src, "--as", "spec-fidelity"]
        )
        .code,
        2
    );
    assert_eq!(
        run(
            &root,
            &["record", &spec, "/no/such.json", "--as", "spec-fidelity"]
        )
        .code,
        1
    );
    let done = run(&root, &["record", &spec, &src, "--as", "spec-fidelity"]);
    assert_eq!(done.code, 0);
    assert!(done.stdout.contains("CLEAR recorded"));
    assert_eq!(run(&root, &["owed", &spec]).code, 0);
    let other = feature(Some(PLAN), None);
    assert_eq!(run(&root, &["owed", &other.display().to_string()]).code, 1);
    assert_eq!(run(&root, &["what"]).code, 2);
    assert_eq!(run(&root, &["record", &spec, &src, "--bad", "x"]).code, 2);
}

// Asserts PLAN_REVIEWED_BEFORE_TICK.reviewer_records.
#[test]
fn the_task_and_block_verdict_verbs() {
    let root = repo();
    feature_at(&root, Some(PLAN_TASKS), None, "375-x");
    let sha = run(&root, &["section-sha", "375", "T05"])
        .stdout
        .trim()
        .to_owned();
    assert_eq!(sha.len(), 64);
    let src = write_json(
        &root,
        "v.json",
        &json!({"section_sha256": sha, "decisions": []}),
    );
    assert_eq!(
        run(&root, &["record-task", "375", "T05", &src, "--as", "main"]).code,
        2
    );
    assert_eq!(
        run(
            &root,
            &["record-task", "999", "T05", &src, "--as", "spec-fidelity"]
        )
        .code,
        2
    );
    assert!(run(
        &root,
        &["record-task", "375", "T05", &src, "--as", "spec-fidelity"]
    )
    .stdout
    .contains("CLEAR recorded for 375-x T05 (0 decision(s))"));
    let empty = write_json(&root, "e.json", &json!({}));
    assert_eq!(
        run(
            &root,
            &["record-task", "375", "T05", &empty, "--as", "spec-fidelity"]
        )
        .code,
        1
    );
    let key = "## T06 the wells";
    let block = super::sections::block_digest("## T06 the wells\n\n- a well by the kitchen\n");
    let src = write_json(
        &root,
        "b.json",
        &json!({"blocks": {key: block}, "decisions": []}),
    );
    assert!(run(
        &root,
        &["record-blocks", "375", &src, "--as", "spec-fidelity"]
    )
    .stdout
    .contains("for 1 block(s)"));
    let slimmed = run(&root, &["slim", "375"]);
    assert!(
        slimmed.stdout.contains("its verdicts kept"),
        "{}",
        slimmed.stderr
    );
    assert_eq!(run(&root, &["slim", "999"]).code, 2);
    let without = feature_at(&root, Some("# x\n"), None, "376-y");
    assert_eq!(run(&root, &["slim", "376"]).stdout, "");
    assert!(without.is_dir());
}

// Asserts PLAN_REVIEWED_BEFORE_TICK.tick_held and PLAN_LINTED_BEFORE_REVIEW.task_line_held.
#[test]
fn the_decide_commands_and_the_guard_that_waits_for_them() {
    let root = repo();
    let dir = feature_at(&root, Some(PLAN_TASKS), None, "375-x");
    task_files(&dir, "- [ ] T05 the bath\n- [ ] T06 the wells\n");
    plan_files(&dir, PLAN_TASKS);
    let decided = run(&root, &["decide", "375", "T05"]);
    assert!(
        decided
            .stdout
            .contains("MODE 4: PLAN REVIEW of one task's section"),
        "{}",
        decided.stderr
    );
    let manifest = decided
        .stdout
        .split("read ")
        .nth(1)
        .unwrap()
        .split(" and the files")
        .next()
        .unwrap()
        .to_owned();
    assert!(std::fs::read_to_string(manifest)
        .unwrap()
        .contains("TASK=T05"));
    assert_eq!(run(&root, &["decide", "375", "T99"]).code, 2);
    // the dispatch says which later edits void the verdict it asks for
    for said in [
        "decide: the verdict will stand for THIS text of the section.",
        "It is kept across whitespace, re-wrapping, case, punctuation and up to 3 words respelled, none holding a digit, and across a leftover unfilled `make task-add` stub, or an unfilled line of one, removed;",
        "any other edit of the section VOIDS it and owes another round.",
        "An edit while the review runs gets its record refused.",
    ] {
        assert!(decided.stderr.contains(said), "{said}: {}", decided.stderr);
    }
    // the GM's words on the task's own line, in no request.md, refuse it before any dispatch
    task_files(&dir, "- [ ] T05 the bath (the GM, 2026-11-26: 'the bath should stand where the well is')\n- [ ] T06 the wells\n");
    let unheld = run(&root, &["decide", "375", "T05"]);
    assert_eq!(unheld.code, 2, "{}", unheld.stdout);
    assert!(
        unheld.stderr.contains(
            "\n  tasks/F375.T05.md:3: T05's line: 'the bath should stand where the well is'"
        ),
        "{}",
        unheld.stderr
    );
    task_files(&dir, "- [ ] T05 the bath\n- [ ] T06 the wells\n");
    std::fs::create_dir_all(root.join(".tooling")).unwrap();
    std::fs::write(
        root.join(".tooling/feature.json"),
        "{\"feature_directory\": \"specs/open/features/375-x\"}",
    )
    .unwrap();
    let waits = run(&root, &["decided", &root.display().to_string()]);
    assert_eq!(waits.code, 1);
    assert!(waits.stdout.contains("T05: its plan section"));
    let sha = run(&root, &["section-sha", "375", "T05"])
        .stdout
        .trim()
        .to_owned();
    let src = write_json(
        &root,
        "v.json",
        &json!({"section_sha256": sha, "decisions": []}),
    );
    assert_eq!(
        run(
            &root,
            &["record-task", "375", "T05", &src, "--as", "spec-fidelity"]
        )
        .code,
        0
    );
    assert_eq!(
        run(&root, &["decided", &root.display().to_string()]).code,
        0
    );
}

// Asserts PLAN_REVIEWED_BEFORE_TICK.other_holds and PLAN_LINTED_BEFORE_REVIEW.before_review.
// Asserts TASK_APPROACH_ANSWERED.answered_before_tick.
#[test]
fn decide_refuses_on_the_lint_and_on_the_checklist_before_any_review() {
    let root = repo();
    feature_at(
        &root,
        Some("## T05 x\n\nthe GM said \"not in the request at all\".\n"),
        None,
        "375-x",
    );
    let linted = run(&root, &["decide", "375", "T05"]);
    assert_eq!(linted.code, 2);
    assert!(linted.stderr.contains("decide: refused - 1 finding - "));
    assert!(linted.stderr.contains("(1) the section quotes the GM"));
    feature_at(&root, Some(PLAN_TASKS), None, "376-y");
    std::fs::create_dir_all(root.join("docs/process")).unwrap();
    std::fs::write(
        root.join("docs/process/approach-checklist.md"),
        "## A. x\n\n1. one\n",
    )
    .unwrap();
    let asked = run(&root, &["decide", "376", "T05"]);
    assert_eq!(asked.code, 2);
    assert!(asked
        .stderr
        .contains("(1) T05 has no `### T05 Approach` block"));
}

// A section with findings of three kinds is refused once with all three, each with its plan.md line and its fix, so that its builder mends
// them in one round and not one a run.
// Asserts PLAN_LINTED_BEFORE_REVIEW.all_at_once.
#[test]
fn decide_reports_every_finding_of_the_section_in_one_run() {
    let root = repo();
    let plan = "# plan\n\n## T05 x\n\n- **Approach**: the check takes 48 s on a landing.\n\nAs the GM put it, \"not in the request at all\".\n\n### T05 Approach (checklist part A)\n\n4. **World.** The ratio is 7.\n6. **The exits.** Red: ruled through `make arbiter-ask`.\n";
    feature_at(&root, Some(plan), None, "375-x");
    let got = run(&root, &["decide", "375", "T05"]);
    assert_eq!(got.code, 2);
    let told = &got.stderr;
    assert_eq!(told.matches("decide: refused").count(), 1, "{told}");
    assert!(told.contains("3 findings"), "{told}");
    for (line, words, fix) in [
        (5, "takes 48 s", "a figure with a unit"),
        (
            7,
            "not in the request at all",
            "add the GM's words to request.md",
        ),
        (11, "The ratio is 7", "Approach item 4"),
    ] {
        let at = format!("plan.md:{line}");
        let all = [at.as_str(), words, fix].iter().all(|w| told.contains(w));
        assert!(all, "{told}");
    }
}

#[test]
fn a_wording_only_section_is_named_and_a_missing_request_writes_no_bundle() {
    let root = repo();
    feature_at(
        &root,
        Some("## T05 x\n\n### T05 Decisions\n\n**Wording only.** a comment.\n"),
        None,
        "375-x",
    );
    assert!(run(&root, &["decide", "375", "T05"])
        .stdout
        .contains("wording only - no plan review is owed"));
    let dir = feature_at(&root, Some(PLAN_TASKS), None, "376-y");
    std::fs::remove_file(dir.join("request.md")).unwrap();
    let refused = run(&root, &["decide", "376", "T05"]);
    assert_eq!(refused.code, 1);
    assert!(refused.stderr.contains("request.md is missing"));
    let delta = run(&root, &["delta", "376"]);
    assert_eq!(delta.code, 1);
    assert!(delta.stderr.contains("request.md is missing"));
}

// Would catch a builder sent to run `make plan-delta` to be told that nothing more is owed, and another block owed a review left unsaid.
#[test]
fn decide_says_what_plan_delta_would_answer() {
    let root = repo();
    feature_at(&root, Some(PLAN_TASKS), None, "375-x");
    let decide = || run(&root, &["decide", "375", "T05"]);
    let told = decide().stderr;
    assert!(told.contains("decide: beside this section 1 block(s) are owed a review, which make plan-delta dispatches: "), "{told}");
    assert!(told.contains("T06 the wells") && !told.contains("T05 the bath"),);
    let src = write_json(&root, "w.json", &current(&[], "CLEAR", PLAN_TASKS));
    let words = ["record", "375", &src, "--as", "spec-fidelity"];
    assert_eq!(run(&root, &words).code, 0);
    let told = decide().stderr;
    assert!(told.contains("make plan-delta would add nothing: do not run it"),);
}

// Would catch: a section whose review stands sent to another, which plan-delta says nobody owes; and one that owes a review told that it
// owes none - never reviewed, changed since, a block of it taken out, ruled BLOCKED.
// Asserts PLAN_REVIEWED_BEFORE_TICK.blocks_judged.
#[test]
fn decide_dispatches_no_review_of_a_section_whose_verdict_stands() {
    let root = repo();
    let part = "### T05 The door\n\n- a door 3 ft wide by the tub (GUESS)\n\n";
    let plan = PLAN_TASKS.replace("## T06", &format!("{part}## T06"));
    let dir = feature_at(&root, Some(&plan), None, "375-x");
    let asked = |plan: &str| {
        std::fs::write(dir.join("plan.md"), plan).unwrap();
        let said = run(&root, &["decide", "375", "T05"]);
        assert_eq!(said.code, 0, "{}", said.stderr);
        let sent = said.stdout.contains("MODE 4: PLAN REVIEW");
        // the one or the other, and what voids a verdict told only to who asks for one
        assert_eq!(sent, !said.stdout.contains("T05's section stands"));
        assert_eq!(
            sent,
            said.stderr
                .contains("any other edit of the section VOIDS it")
        );
        sent
    };
    let src = write_json(&root, "w.json", &current(&[], "CLEAR", &plan));
    let words = ["record", "375", &src, "--as", "spec-fidelity"];
    assert!(asked(&plan), "never reviewed");
    assert_eq!(run(&root, &words).code, 0);
    assert!(!asked(&plan));
    // another task's block changed is none of this section's
    let elsewhere = plan.replace("a well by the kitchen", "two wells by the stable gate");
    assert!(!asked(&elsewhere));
    assert!(asked(&plan.replace("10 x 8 ft", "20 x 9 ft")));
    assert!(asked(&plan.replace(part, "")), "a block taken out");
    let src = json!({"decisions": [narrow_bad()], "plan_sha256": digest(plan.as_bytes())});
    let src = write_json(&root, "b.json", &src);
    std::fs::write(dir.join("plan.md"), &plan).unwrap();
    let words = ["record", "375", &src, "--as", "spec-fidelity"];
    assert_eq!(run(&root, &words).code, 0);
    assert!(asked(&plan), "ruled BLOCKED");
}

// Asserts PLAN_REVIEWED_BEFORE_TICK.blocks_judged and PLAN_LINTED_BEFORE_REVIEW.before_review.
// Asserts TASK_APPROACH_ANSWERED.stamp_not_ahead.
#[test]
fn the_delta_owes_changed_blocks_and_says_when_none_is() {
    let root = repo();
    let dir = feature_at(&root, Some(PLAN_TASKS), None, "375-x");
    let owed = run(&root, &["delta", "375"]);
    assert!(
        owed.stdout
            .contains("changed block(s) of feature 375-x's plan"),
        "{}",
        owed.stderr
    );
    let src = write_json(&root, "w.json", &current(&[], "CLEAR", PLAN_TASKS));
    assert_eq!(
        run(&root, &["record", "375", &src, "--as", "spec-fidelity"]).code,
        0
    );
    assert!(run(&root, &["delta", "375"])
        .stdout
        .contains("no block of 375-x's plan is owed"));
    plan_files(
        &dir,
        PLAN_TASKS.replace("**D1 - a decision.**", "(observed 2099-01-01T00:00Z)"),
    );
    assert_eq!(run(&root, &["delta", "375"]).code, 0);
    plan_files(
        &dir,
        format!("{PLAN_TASKS}\n### T07 part B (2099-01-01T00:00Z)\n\nx\n"),
    );
    let ahead = run(&root, &["delta", "375"]);
    assert_eq!(ahead.code, 1);
    assert!(ahead.stderr.contains("stamped after the clock"));
    plan_files(
        &dir,
        format!("{PLAN_TASKS}\n## T07 x\n\nthe GM said \"words nobody said\".\n"),
    );
    let linted = run(&root, &["delta", "375"]);
    assert_eq!(linted.code, 1);
    assert!(linted.stderr.contains("refused, no bundle written"));
    assert_eq!(run(&root, &["delta", "999"]).code, 2);
    let blocked = write_json(
        &root,
        "x.json",
        &json!({"blocks": {"## T07 x": super::sections::block_digest("## T07 x\n")}, "decisions": []}),
    );
    plan_files(&dir, format!("{PLAN_TASKS}\n## T07 x\n"));
    let bad = current(
        &[narrow_bad()],
        "BLOCKED",
        &format!("{PLAN_TASKS}\n## T07 x\n"),
    );
    let src = write_json(&root, "w.json", &bad);
    assert_eq!(
        run(&root, &["record", "375", &src, "--as", "spec-fidelity"]).code,
        0
    );
    assert!(run(&root, &["delta", "375"]).stdout.contains("MODE 4"));
    assert!(blocked.ends_with("x.json"));
}

#[test]
fn archive_and_accept_verbs() {
    let root = repo();
    let dir = feature_at(&root, Some(PLAN_TASKS), None, "375-x");
    assert!(run(&root, &["archive", "375"])
        .stdout
        .contains("0 task section(s) moved"));
    task_files(&dir, "- [x] T05 the bath\n- [ ] T06 the wells\n");
    let src = write_json(&root, "w.json", &current(&[], "CLEAR", PLAN_TASKS));
    assert_eq!(
        run(&root, &["record", "375", &src, "--as", "spec-fidelity"]).code,
        0
    );
    let said = run(&root, &["archive", "375"]).stdout;
    assert!(said.contains("1 task section(s) moved to 375-x/plan-done.md: T05"));
    // ...and the ticked line stays where it is: no list is archived beside the plan
    assert!(!dir.join("tasks-done.md").exists());
    std::fs::write(dir.join("tasks-done.md"), "- [x] T07 x\n").unwrap();
    // a split feature's archive folded into its parts, and a fold that cannot write is the verb's failure
    std::fs::create_dir_all(dir.join("archive")).unwrap();
    std::fs::write(dir.join("archive/tasks-done"), "in the way").unwrap();
    let fold = run(&root, &["archive", "375"]);
    assert_eq!(fold.code, 1);
    assert!(
        fold.stderr.starts_with("plan-archive: ") && fold.stderr.contains("archive/tasks-done"),
        "{}",
        fold.stderr
    );
    std::fs::remove_dir_all(dir.join("archive")).unwrap();
    std::fs::remove_file(dir.join("tasks-done.md")).unwrap();
    task_files(&dir, "- [ ] T06 the wells\n");
    assert_eq!(run(&root, &["arbiter-accept", "999", "x"]).code, 2);
    let trigger = "round:spec-fidelity|plan:375-x#T06@3";
    assert_eq!(run(&root, &["arbiter-accept", "375", trigger]).code, 2);
    std::fs::write(
        dir.join("arbiter.jsonl"),
        format!("{}\n", json!({"trigger": trigger, "ruling": "accept"})),
    )
    .unwrap();
    assert!(run(&root, &["arbiter-accept", "375", trigger])
        .stdout
        .contains("recorded CLEAR on"));
    assert_eq!(run(&root, &["arbiter-accept", "375", "no-such"]).code, 1);
}

// Asserts PLAN_REVIEWED_BEFORE_TICK.push_scope.
#[test]
fn the_push_verb_lists_what_it_owes() {
    let root = repo();
    std::fs::write(root.join("README"), "x").unwrap();
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "base"]);
    git(&root, &["update-ref", "refs/remotes/origin/main", "HEAD"]);
    let dir = feature_at(&root, Some(PLAN), None, "001-a");
    task_files(&dir, TASKS.replace("- [ ] T01", "- [x] T01"));
    plan_files(&dir, PLAN);
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "work"]);
    let owed = run(&root, &["push"]);
    assert_eq!(owed.code, 1);
    assert!(owed
        .stdout
        .starts_with("specs/open/features/001-a\tplan-review-missing\t"));
    assert_eq!(run(&root, &["push", "HEAD..HEAD"]).code, 0);
}

// Asserts PLAN_REVIEWED_BEFORE_TICK.tick_held.
#[test]
fn a_tick_is_refused_then_escaped_only_with_a_reason_and_recorded() {
    let dir = feature(Some(PLAN), None);
    let root = dir.parent().unwrap().parent().unwrap().to_owned();
    std::fs::create_dir_all(root.join(".git")).unwrap();
    let spec = dir.display().to_string();
    let ask = |escaped: Option<&str>| super::tick_gate(&dir, &root, escaped, "T01");
    let (ok, refused) = ask(None);
    assert!(
        !ok && refused.contains("no current CLEAR review") && refused.contains("make plan-verdict")
    );
    assert!(ask(Some("x")).1.contains("needs a REASON"));
    let (ok, passed) = ask(Some("a superseded plan nobody implements"));
    assert!(ok && passed.contains("BYPASSED"));
    let month = std::fs::read_dir(karo_records::records::log_dir(&root, "bypass-log"))
        .unwrap()
        .next()
        .unwrap()
        .unwrap()
        .path();
    let entries: Vec<_> = std::fs::read_dir(month).unwrap().flatten().collect();
    assert_eq!(entries.len(), 1);
    assert!(std::fs::read_to_string(entries[0].path())
        .unwrap()
        .contains("a superseded plan"));
    let src = write_json(&root, "w.json", &current(&[], "CLEAR", PLAN));
    assert_eq!(
        run(&root, &["record", &spec, &src, "--as", "spec-fidelity"]).code,
        0
    );
    assert_eq!(ask(None), (true, String::new()));
}

// The bypass records of `root`, oldest first.
fn bypass_records(root: &Path) -> Vec<Value> {
    let mut files: Vec<PathBuf> =
        std::fs::read_dir(karo_records::records::log_dir(root, "bypass-log"))
            .into_iter()
            .flatten()
            .flatten()
            .flat_map(|month| std::fs::read_dir(month.path()).unwrap().flatten())
            .map(|e| e.path())
            .collect();
    files.sort();
    files
        .iter()
        .map(|f| serde_json::from_str(&std::fs::read_to_string(f).unwrap()).unwrap())
        .collect()
}

// Asserts PLAN_REVIEWED_BEFORE_TICK.escape_when_held.
#[test]
fn an_escape_is_dropped_where_the_gate_owes_nothing_and_its_record_carries_what_was_held() {
    // a standing reason is carried on where the gate owes nothing, and its record would then name a cause the gate never had: so a clean
    // gate honors no escape, and an honored one records what was held
    let root = repo();
    std::fs::write(root.join("README"), "x").unwrap();
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "base"]);
    let base = git(&root, &["rev-parse", "HEAD"]);
    let dir = feature_at(&root, Some(PLAN_TASKS), None, "375-x");
    let top = root.display().to_string();
    let spec = dir.display().to_string();
    let src = write_json(&root, "w.json", &current(&[], "CLEAR", PLAN_TASKS));
    assert_eq!(
        run(&root, &["record", &spec, &src, "--as", "spec-fidelity"]).code,
        0
    );
    task_files(
        &dir,
        "- [x] T05 the bath
",
    );
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "reviewed"]);
    let range = format!("{base}..HEAD");
    let ask = |escaped: &str| super::tick_gate(&dir, &root, Some(escaped), "T05");
    // clean: a standing reason and a bare token alike are told to go, the tick proceeds and nothing is recorded
    for carried in ["unfilled template sections of tasks not started", "x"] {
        assert_eq!(
            ask(carried),
            (
                true,
                "tick: the plan gate owes nothing - drop PLAN_REVIEW_OK".to_owned()
            )
        );
    }
    assert_eq!(
        super::tick_gate(&dir, &root, Some(""), "T05"),
        (true, String::new())
    );
    assert_eq!(bypass_records(&root), Vec::<Value>::new());
    // held: the bath's section changed after its review, at the tick and at the push
    plan_files(
        &dir,
        PLAN_TASKS.replace("10 x 8 ft", "30 x 20 ft with a second tub"),
    );
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "edited"]);
    assert!(ask("the bath is superseded by 380").1.contains("BYPASSED"));
    assert_eq!(
        run(
            &root,
            &[
                "door",
                "bypass-record",
                &top,
                "push",
                "the bath is superseded",
                &range
            ]
        )
        .code,
        0
    );
    let held = json!([{"feature": "specs/open/features/375-x", "rule": "plan-review-stale", "blocks": ["## T05 the bath (amendment 1)"]}]);
    let records = bypass_records(&root);
    assert_eq!(records.len(), 2);
    for record in &records {
        assert_eq!(record["held"], held, "{record}");
    }
    // the tick's record names the task asked for, so `make audit` can count its escapes by task; a push asks none
    for record in &records {
        let task = (record["target"] == "plan-gate tick 375-x").then(|| json!("T05"));
        assert_eq!(record.get("task"), task.as_ref(), "{record}");
    }
    // a feature held on no block of its own (no record of a review) lists none
    std::fs::remove_file(karo_records::features::review_record::path(&dir)).unwrap();
    assert!(ask("the record is rebuilt next").1.contains("BYPASSED"));
    assert!(bypass_records(&root).iter().any(|r| r["held"]
        == json!([{"feature": "specs/open/features/375-x", "rule": "plan-review-missing", "blocks": []}])));
}

#[test]
fn the_door_keeps_only_the_push_s_bypass_record_and_the_tick_s_asks_are_public() {
    // the door's two verbs are `plan-gate.sh`'s bypass record and the review-round guard's active task; what the tick asks of the plan it
    // asks in process
    let root = repo();
    let dir = feature_at(&root, Some(PLAN_TASKS), None, "375-x");
    let top = root.display().to_string();
    assert_eq!(
        run(
            &root,
            &["door", "bypass-record", &top, "push", "a reason given"]
        )
        .code,
        0
    );
    assert_eq!(run(&root, &["door", "task-sections"]).code, 2);
    // the review-round guard's question
    assert_eq!(
        run(&root, &["door", "active-task", &top]).stdout,
        "[null,\"\"]\n"
    );
    assert_eq!(
        super::approach_refusal(&dir, &root, "T05", None, true),
        None
    );
    assert_eq!(super::archive_finished(&dir), Vec::<String>::new());
    assert!(!super::section_wording_only("x"));
}

#[test]
fn the_approach_verbs_record_their_run() {
    let root = repo();
    let dir = feature_at(&root, Some("## T05 x\n"), None, "375-x");
    std::fs::create_dir_all(root.join("docs/process")).unwrap();
    std::fs::write(
        root.join("docs/process/approach-checklist.md"),
        "## A. x\n\n1. one\n",
    )
    .unwrap();
    let refused = run(&root, &["approach", "owed", "375", "T05"]);
    assert_eq!(refused.code, 1);
    assert!(refused.stdout.contains("no `### T05 Approach`"));
    plan_files(&dir, "## T05 x\n\n### T05 Approach\n\n1. **a** b\n");
    assert_eq!(run(&root, &["approach", "owed", "375", "T05"]).stdout, "");
    assert_eq!(run(&root, &["approach", "ruled", "x"]).stdout, "");
    assert_eq!(
        run(&root, &["approach", "owe-in-flight", "x", "B"]).stdout,
        ""
    );
    assert_eq!(run(&root, &["approach", "nonsense"]).code, 2);
    let usage = std::fs::read_to_string(root.join(".git/tool-usage.jsonl")).unwrap();
    assert!(
        usage.contains("\"tool\": \"approach_gate\"") && usage.contains("\"outcome\": \"refused\"")
    );
}

#[test]
fn the_records_are_written_with_one_space_and_a_newline() {
    assert_eq!(
        super::pretty(&json!({"a": [1], "é": {}})),
        "{\n \"a\": [\n  1\n ],\n \"é\": {}\n}\n"
    );
    assert_eq!(super::today().len(), 10);
    assert_eq!(super::now_utc().len(), 20);
}

#[test]
fn a_tree_with_no_dev_directory_records_no_bypass() {
    let root = scratch("nodev");
    super::bypass_record(&root, "push", "a reason given", None, None);
    assert!(!root.join("dev").exists() && !root.join(".git").exists());
}

// Asserts TASK_APPROACH_ANSWERED.trigger_owes.
#[test]
fn the_verbs_report_what_is_owed_after_and_read_the_active_feature() {
    let root = repo();
    let dir = feature_at(
        &root,
        Some("# p\n\n### T05 Decisions\n\n**D1 - x.** first\n"),
        None,
        "375-x",
    );
    std::fs::create_dir_all(root.join("docs/process")).unwrap();
    std::fs::write(
        root.join("docs/process/approach-checklist.md"),
        "## A. x\n\n1. one\n\n## B. y\n\n1. two\n",
    )
    .unwrap();
    let key = "### T05 Decisions";
    let first = super::sections::block_digest("### T05 Decisions\n\n**D1 - x.** first\n");
    let src = write_json(
        &root,
        "a.json",
        &json!({"blocks": {key: first}, "decisions": []}),
    );
    assert_eq!(
        run(
            &root,
            &["record-blocks", "375", &src, "--as", "spec-fidelity"]
        )
        .code,
        0
    );
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "reviewed"]);
    let changed = "### T05 Decisions\n\n**D1 - x.** a wholly different rule stated here\n";
    plan_files(&dir, format!("# p\n\n{changed}"));
    let src = write_json(
        &root,
        "b.json",
        &json!({"blocks": {key: super::sections::block_digest(changed)}, "decisions": []}),
    );
    assert!(run(
        &root,
        &["record-blocks", "375", &src, "--as", "spec-fidelity"]
    )
    .stdout
    .contains("approach owed: re-decided:"));
    std::fs::write(&src, "not json").unwrap();
    assert_eq!(
        run(
            &root,
            &["record-blocks", "375", &src, "--as", "spec-fidelity"]
        )
        .code,
        1
    );
    std::fs::create_dir_all(root.join(".tooling")).unwrap();
    std::fs::write(
        root.join(".tooling/feature.json"),
        "{\"feature_directory\": \"specs/open/features/375-x\"}",
    )
    .unwrap();
    assert!(super::active_feature(&root).is_some_and(|d| d.ends_with("375-x")));
    // the review-round guard's door question names it too
    let top = root.display().to_string();
    assert!(run(&root, &["door", "active-task", &top])
        .stdout
        .contains("375-x"));
    assert!(run(&root, &["approach", "ruled", "hour:1"])
        .stdout
        .contains("approach owed: hour:1"));
    assert_eq!(super::cli(&["no-such-verb".to_owned()], &root).code, 2);
}

#[test]
fn what_the_other_tools_ask_of_the_plan_answers_nothing_on_an_empty_tree() {
    let root = crate::checks::scratch("plan-asked");
    assert_eq!(super::owe_in_flight(&root, "t", "B"), None);
    assert_eq!(super::active_feature(&root), None);
    assert_eq!(super::resolve_feature("999", &root), None);
    assert_eq!(super::approach_ruled(&root, "t"), None);
    assert!(super::arbiter_accept_listed(&root, "t").blocks.is_empty());
}

// A TICK ASKS ITS OWN TASK'S SECTION AND WHAT IT CITES, and no other block: not a ticked task's section, one outside every task's
// section, or an open task's, which its own tick asks. A tick that asked the whole feature would be refused on other tasks'
// work.
// Asserts PLAN_REVIEWED_BEFORE_TICK.tick_scope.
#[test]
fn a_tick_answers_for_its_own_section_the_ticked_ones_and_the_shared_blocks() {
    let root = repo();
    let template = PLAN_TASKS.replace(
        "## T05 the bath (amendment 1)",
        "## T05 (<why: the finding>)",
    );
    let dir = feature_at(&root, Some(&template), None, "375-x");
    let boxes = "# Tasks\n\n- [ ] T05 the bath\n- [ ] T06 the wells\n";
    task_files(&dir, boxes);
    let src = write_json(&root, "w.json", &current(&[], "CLEAR", &template));
    assert_eq!(
        run(&root, &["record", "375", &src, "--as", "spec-fidelity"]).code,
        0
    );
    // T05's builder fills its template - heading and body - and its section is reviewed; T06's is edited, nobody's tick yet
    let plan = PLAN_TASKS
        .replace(
            "- the bath 10 x 8 ft (GUESS)",
            "- the bath 10 x 8 ft (GUESS), measured from the plan",
        )
        .replace(
            "- a well by the kitchen\n",
            "- a well by the kitchen, its depth to be measured\n",
        );
    plan_files(&dir, &plan);
    let sha = run(&root, &["section-sha", "375", "T05"])
        .stdout
        .trim()
        .to_owned();
    let v = write_json(
        &root,
        "t.json",
        &json!({"section_sha256": sha, "decisions": []}),
    );
    assert_eq!(
        run(
            &root,
            &["record-task", "375", "T05", &v, "--as", "spec-fidelity"]
        )
        .code,
        0
    );
    let ask = |t: &str| super::tick_gate(&dir, &root, None, t);
    // neither an open task's section nor T05's own old heading holds T05's tick
    assert_eq!(ask("T05"), (true, String::new()));
    // the builder-stop guard's question: T05 may stop, T06 not; a feature or task with no section, or an unread root, passes
    let top = root.display().to_string();
    assert_eq!(
        run(&root, &["decided", &top, "375", "T05"]),
        crate::Reply {
            stdout: String::new(),
            stderr: String::new(),
            code: 0
        }
    );
    let held = run(&root, &["decided", &top, "375", "T06"]);
    assert_eq!(held.code, 1);
    assert!(held.stdout.contains("375-x T06: its plan section carries no current CLEAR verdict - run `make decide F=375 T=T06`"), "{}", held.stdout);
    for (f, t) in [("999", "T05"), ("375", "T09")] {
        assert_eq!(run(&root, &["decided", &top, f, t]).code, 0);
    }
    // a deferral that names no filed task holds the stop, whatever the verdict
    let deferred = format!("{plan}\n**Found and left?**\n- a leak in the drain, which floods the bath. Not fixed here: it needs a new pipe.\n");
    plan_files(&dir, &deferred);
    let held = run(&root, &["decided", &top, "375", "T06"]);
    assert!(held.stdout.contains("; and a found-and-left deferral names no filed open task - file it (`make task-add F=375 KIND=<kind>/<domain> TITLE="), "{}", held.stdout);
    plan_files(&dir, &plan);
    // T06's own tick still owes its review
    let (ok, why) = ask("T06");
    assert!(!ok && why.contains("T06 the wells"), "{why}");
    // T06 ticked: its section answers to the push, and a later tick that cites none of it is asked nothing
    task_files(&dir, boxes.replace("- [ ] T06", "- [x] T06"));
    assert_eq!(ask("T05"), (true, String::new()));
    task_files(&dir, boxes);
    // a block outside every task's section, changed: asked of no tick that does not cite it
    plan_files(
        &dir,
        plan.replace(
            "Each tub by a door.",
            "Each tub by a door, and a drain beside it.",
        ),
    );
    assert_eq!(ask("T05"), (true, String::new()));
}

// The steps a walk of `go` is told, in order.
fn walked(go: impl FnOnce()) -> Vec<String> {
    let told = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let to = std::sync::Arc::clone(&told);
    let write = move |e: &karo_os::steps::Ended| to.lock().unwrap().push(e.step.clone());
    let first = ("first", std::time::SystemTime::now());
    karo_os::steps::walk(first, std::sync::Arc::new(write), go, |()| 0);
    let told = told.lock().unwrap().clone();
    told
}

// Asserts GATE_TIME_ATTRIBUTED.parts_with_total.
// Would catch a step of `make decide` that names none of its time, in the event log one span from its start to its end.
#[test]
fn decide_names_each_of_its_steps() {
    let root = repo();
    let dir = feature_at(&root, Some(PLAN_TASKS), None, "375-x");
    task_files(&dir, "- [ ] T05 the bath\n- [ ] T06 the wells\n");
    plan_files(&dir, PLAN_TASKS);
    let steps = walked(|| assert_eq!(run(&root, &["decide", "375", "T05"]).code, 0));
    let own = [
        "first",
        "decide:lint",
        "decide:approach",
        "decide:questions",
        "decide:change",
        "decide:checklist",
        "decide:rule",
        "decide:bundle",
        "decide:told",
    ];
    assert_eq!(steps, own);
    feature_at(
        &root,
        Some("## T05 x\n\nthe GM said \"not in the request at all\".\n"),
        None,
        "376-y",
    );
    let refused = walked(|| assert_eq!(run(&root, &["decide", "376", "T05"]).code, 2));
    assert_eq!(refused.last().unwrap(), "decide:size");
}
