// The checklist's form and a reply's completeness on scratch files.

use super::{cli, form, reply};
use crate::checks::process_idents::{judge, DIR};
use crate::checks::tests::{held, put};
use crate::checks::Outcome;

// A checklist that passes: its PROCESS tag, two items, each with its evidence and origin, the open question last.
const FORM: &str = "# SOME_RULE: self-assessment
<!-- PROCESS: SOME_RULE -->

- [ ] The builder count stays under the machine's measured capacity.
  evidence: the latest capacity run's figure, with its command
  origin: docs/process/NO_POLLING/measurements/2026-12-01/capacity/results.md
- [ ] No builder waited on a tree past ten minutes.
  evidence: make pool-waits' longest wait
  origin: CR-4

## What is wrong that no item covers?
";

// A complete reply: one of each verdict, each with what it needs, an answer to the open question.
const REPLY: &str = "# SOME_RULE: self-assessment
<!-- PROCESS: SOME_RULE -->

- [x] The builder count stays under the machine's measured capacity.
  evidence: the latest capacity run's figure, with its command
  origin: docs/process/NO_POLLING/measurements/2026-12-01/capacity/results.md
  verdict: MET
  evidence: 5 builders against a measured 6 (make capacity, 2026-12-07)
- [x] No builder waited on a tree past ten minutes.
  evidence: make pool-waits' longest wait
  origin: CR-4
  verdict: NOT MET
  short: the longest wait was 14 minutes
- [x] The pool idles no tree overnight.
  evidence: the overnight log
  origin: an incident of 2026-12-02
  verdict: N/A
  why: the pool does not run overnight since 468 T140
- [x] A run's throughput is above the last.
  evidence: two throughput runs
  origin: CR-9
  verdict: NEEDS-MEASUREMENT

## What is wrong that no item covers?

- [ ] A proposed item, not an item: no verdict asked.
";

fn ident_with(root: &std::path::Path, checklist: &str) {
    for (file, text) in [
        ("decision.md", "# The decision\n"),
        ("history.md", "- 2026-12-07: written.\n"),
        (
            "ident.json",
            r#"{"label": "CONVENTION", "triggers": [{"kind": "event", "case": "the first case"}], "enforcement": {"none": "none yet"}, "self_assessment": [{"kind": "checklist", "what": "self-assessment.md"}]}"#,
        ),
        ("self-assessment.md", checklist),
    ] {
        put(root, &format!("{DIR}/SOME_RULE/{file}"), text);
    }
}

fn idents_problems(checklist: &str) -> Vec<String> {
    let root = held("psa-form");
    ident_with(&root, checklist);
    judge(&root, "2026-12-07", None).problems
}

fn run(text: &str) -> Outcome {
    let root = held("psa-reply");
    put(&root, "reply.md", text);
    cli(&[root.join("reply.md").display().to_string()])
}

fn refused(text: &str, says: &str) {
    let out = run(text);
    assert_eq!(out.code, 1, "{}", out.stdout);
    assert!(out.stderr.contains(says), "{}", out.stderr);
}

// Asserts DECISION_SELF_ASSESSED.checklist_is_answer_form.
#[test]
fn a_checklist_with_each_item_s_evidence_and_origin_and_the_question_last_passes() {
    assert_eq!(idents_problems(FORM), Vec::<String>::new());
    assert!(form(FORM).is_empty());
}

// Asserts DECISION_SELF_ASSESSED.checklist_is_answer_form.
#[test]
fn a_checklist_item_lacking_its_evidence_or_the_question_not_last_fails_the_idents_check() {
    let no_evidence = FORM.replace("  evidence: make pool-waits' longest wait\n", "");
    let problems = idents_problems(&no_evidence);
    assert_eq!(problems.len(), 1, "{problems:?}");
    let first = problems[0].as_str();
    let at = "docs/process/SOME_RULE/self-assessment.md:7: ";
    assert!(first.starts_with(at), "{first}");
    assert!(first.contains("states no evidence"), "{first}");
    let empty_evidence = FORM.replace("evidence: make pool-waits' longest wait", "evidence:");
    assert!(form(&empty_evidence)[0].1.contains("states no evidence"));
    let no_question = FORM.replace("## What is wrong that no item covers?\n", "");
    assert_eq!(idents_problems(&no_question), vec!["docs/process/SOME_RULE/self-assessment.md: does not end in the open question - its last heading is `## What is wrong that no item covers?`, after every item (spec FR-024)".to_owned()]);
    assert!(form(&no_question)[0]
        .1
        .contains("does not end in the open question"));
    let heading_after = format!("{FORM}\n## Notes\n");
    assert!(form(&heading_after)[0]
        .1
        .contains("the open question is not last"));
    let item_after = format!("{FORM}\n- [ ] A late item.\n  evidence: e\n  origin: o\n");
    assert!(form(&item_after)[0]
        .1
        .contains("the open question is not last"));
    let none = "# SOME_RULE\n\n## What is wrong that no item covers?\n";
    assert!(form(none)[0].1.contains("holds no item"));
    assert_eq!(form(none)[0].0, 0);
}

// Asserts DECISION_SELF_ASSESSED.checklist_is_answer_form.
#[test]
fn a_complete_reply_passes_whatever_its_verdicts_needs_measurement_included() {
    let out = run(REPLY);
    assert_eq!(out.code, 0, "{}", out.stderr);
    assert!(
        out.stdout
            .contains("4 item(s): 1 MET, 1 NOT MET, 1 N/A, 1 NEEDS-MEASUREMENT; complete"),
        "{}",
        out.stdout
    );
    let all_short = REPLY
        .replace(
            "verdict: MET\n  evidence: 5 builders",
            "verdict: NOT MET\n  short: 5 builders",
        )
        .replace("verdict: N/A\n  why:", "verdict: NOT MET\n  short:")
        .replace(
            "verdict: NEEDS-MEASUREMENT",
            "verdict: NOT MET\n  short: no second run",
        );
    assert_eq!(run(&all_short).code, 0, "{}", run(&all_short).stderr);
}

// Asserts DECISION_SELF_ASSESSED.checklist_is_answer_form.
#[test]
fn an_item_with_no_verdict_or_a_word_outside_the_four_fails() {
    refused(
        &REPLY.replace("  verdict: NEEDS-MEASUREMENT\n", ""),
        "reply.md:19: ",
    );
    refused(
        &REPLY.replace("  verdict: NEEDS-MEASUREMENT\n", ""),
        "has no verdict",
    );
    refused(
        &REPLY.replace("verdict: NEEDS-MEASUREMENT", "verdict: considered"),
        "\"considered\" is not a verdict",
    );
    refused(
        &REPLY.replace("verdict: NEEDS-MEASUREMENT", "verdict: met"),
        "\"met\" is not a verdict",
    );
    refused(
        &REPLY.replace("verdict: NEEDS-MEASUREMENT", "verdict:"),
        "\"\" is not a verdict",
    );
    refused(
        &REPLY.replace("verdict: NEEDS-MEASUREMENT", "verdict: MET\n  verdict: N/A"),
        "2 verdicts",
    );
}

// Asserts DECISION_SELF_ASSESSED.checklist_is_answer_form.
#[test]
fn a_met_with_no_evidence_an_n_a_with_no_why_or_a_not_met_with_no_short_fails() {
    // the requirement's evidence: above the verdict is not the answer's
    refused(
        &REPLY.replace(
            "  evidence: 5 builders against a measured 6 (make capacity, 2026-12-07)\n",
            "",
        ),
        "MET with no evidence",
    );
    refused(
        &REPLY.replace(
            "  why: the pool does not run overnight since 468 T140\n",
            "",
        ),
        "N/A with no why",
    );
    refused(
        &REPLY.replace(
            "  why: the pool does not run overnight since 468 T140\n",
            "  why:\n",
        ),
        "N/A with no why",
    );
    let out = run(&REPLY.replace("  short: the longest wait was 14 minutes\n", ""));
    assert_eq!(out.code, 1);
    assert!(
        out.stderr.contains("NOT MET with no short"),
        "{}",
        out.stderr
    );
    assert!(out.stderr.contains("1 problem(s)"), "{}", out.stderr);
}

// Asserts DECISION_SELF_ASSESSED.checklist_is_answer_form.
#[test]
fn an_item_naming_no_origin_is_listed_as_a_pruning_candidate_and_never_fails() {
    let out = run(&REPLY
        .replace("  origin: CR-4\n", "")
        .replace("origin: CR-9", "origin:"));
    assert_eq!(out.code, 0, "{}", out.stderr);
    assert!(
        out.stdout.contains(
            "pruning candidate: reply.md:9 No builder waited on a tree past ten minutes."
        ),
        "{}",
        out.stdout
    );
    assert!(
        out.stdout.contains("pruning candidate: reply.md:18 "),
        "{}",
        out.stdout
    );
    assert!(
        out.stdout.contains("2 pruning candidate(s)"),
        "{}",
        out.stdout
    );
    assert!(form(&FORM.replace("  origin: CR-4\n", "")).is_empty());
}

#[test]
fn evidence_runs_over_its_continuation_lines_and_a_fence_holds_no_item() {
    let fenced = REPLY.replace(
        "  evidence: 5 builders against a measured 6 (make capacity, 2026-12-07)\n",
        "  evidence:\n  ```\n- [ ] not an item: the command's output\n  ```\n",
    );
    let out = run(&fenced);
    assert_eq!(out.code, 0, "{}", out.stderr);
    assert!(out.stdout.contains("4 item(s)"), "{}", out.stdout);
    let prose = REPLY.replace(
        "  verdict: NEEDS-MEASUREMENT\n",
        "Prose ends the item.\n  verdict: NEEDS-MEASUREMENT\n",
    );
    refused(&prose, "has no verdict");
    let reply_x = reply(REPLY);
    assert!(reply_x.problems.is_empty() && reply_x.pruning.is_empty());
}

#[test]
fn a_reply_keeps_each_item_s_verdict_for_the_diff_of_two_copies() {
    let read = reply(&REPLY.replace("verdict: NEEDS-MEASUREMENT", "verdict: considered"));
    let got: Vec<(usize, Option<&str>)> =
        read.answers.iter().map(|a| (a.line, a.verdict)).collect();
    assert_eq!(
        got,
        vec![
            (4, Some("MET")),
            (9, Some("NOT MET")),
            (14, Some("N/A")),
            (19, None)
        ]
    );
    assert_eq!(
        read.answers[1].title,
        "No builder waited on a tree past ten minutes."
    );
}

#[test]
fn the_command_line_wants_one_readable_file() {
    assert_eq!(cli(&[]).code, 2);
    assert_eq!(cli(&["a".to_owned(), "b".to_owned()]).code, 2);
    assert_eq!(cli(&["--help".to_owned()]).code, 2);
    let out = cli(&["/nonexistent/479-t08/reply.md".to_owned()]);
    assert_eq!(out.code, 1);
    assert!(out.stderr.contains("cannot read"), "{}", out.stderr);
}
