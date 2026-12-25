// The push's rows a filing brings, each held at the filing onto `staging` and, where `staging` holds what `develop` lacks, at
// the lay onto `develop`.

use std::path::Path;

use l7r_base::tempdir::TempDir;
use l7r_gate_core::ci::fixtures::{git, put};

use crate::held::bare as repo;

use super::super::{held, newly};

const DIR: &str = "specs/451-x";
// The record's pages, apart from the names below: the pointer check reads this source too, and none of them is a page of this tree.
const PAGES: &str = "research/questions";
const SPEC: &str = "# Feature\n\n**Status**: Draft\n**Affects**: tooling\n\n## Review history\n\n- Round 1: spec-fidelity FAITHFUL.\n";
const TASKS: &str = "# Tasks\n\n- [ ] T8 eight\n- [ ] T9 nine\n";

// `files` committed on the tree's HEAD; the commit.
fn on(root: &Path, files: &[(&str, &str)]) -> String {
    for (rel, text) in files {
        put(root, rel, text);
    }
    git(root, &["add", "-A"]);
    git(root, &["commit", "-qm", "a commit"]);
    git(root, &["rev-parse", "HEAD"])
}

// A repository at review-tier `builder` whose feature 451 has a FAITHFUL spec, an open task and no plan review; its commit.
fn world(tag: &str) -> (TempDir, String) {
    let root = repo(tag);
    let at = on(
        &root,
        &[
            (
                "docs/settings/switches.json",
                "{\"review-tier\": {\"state\": \"builder\"}}\n",
            ),
            ("research/contents.json", "{\"sections\": []}\n"),
            (&format!("{PAGES}/0001-here.html"), "x\n"),
            (&format!("{DIR}/spec.md"), SPEC),
            (&format!("{DIR}/tasks.md"), TASKS),
            (&format!("{DIR}/plan.md"), "# Plan\n"),
        ],
    );
    (root, at)
}

// The one why `root`'s move `from` -> `to` is held for.
fn why(root: &Path, from: &str, to: &str) -> String {
    let mut all = held(root, from, to).unwrap();
    assert_eq!(all.len(), 1, "{all:?}");
    assert_eq!(newly(root, from, to).unwrap(), all);
    let one = all.remove(0);
    assert_eq!(one.dir, DIR);
    one.why
}

// Asserts LANDING_TAKES_FINISHED_WORK.filing_holds_back.
#[test]
fn a_tick_with_no_plan_review_is_held_and_a_withdrawal_is_not() {
    let (root, tip) = world("held-rows-tick");
    let tasks = format!("{DIR}/tasks.md");
    let line = TASKS.replace("[ ] T9", "[x] T9");
    let gone = line.replace("nine\n", "nine Withdrawn 2026-12-21: measured elsewhere\n");
    let to = on(&root, &[(&tasks, &gone)]);
    assert_eq!(held(&root, &tip, &to).unwrap(), []);
    let ticked = on(&root, &[(&tasks, &line)]);
    let said = why(&root, &tip, &ticked);
    let gate = "the plan gate refuses it: no plan review recorded";
    assert!(said.starts_with(gate), "{said}");
    // the feature stands refused there: the next filing in it brings nothing
    let next = on(&root, &[(&tasks, &format!("{line}- [ ] T10 ten\n"))]);
    assert_eq!(held(&root, &ticked, &next).unwrap(), []);
}

// Asserts LANDING_TAKES_FINISHED_WORK.filing_holds_back.
// Asserts GM_REVIEW_AFTER_LANDING.owed_question_holds.
#[test]
fn a_spec_lint_finding_a_pointer_and_an_owed_question_are_held_each_named() {
    let (root, tip) = world("held-rows-each");
    let rows = "{\"kind\": \"question\", \"status\": \"owed\", \"question\": \"which wall?\"}\n";
    let plan = format!("# Plan\n\n{PAGES}/0001-here.html\n{PAGES}/0002-gone.html\n");
    let to = on(
        &root,
        &[
            (&format!("{DIR}/plan.md"), &plan),
            (
                &format!("{DIR}/tasks.md"),
                &format!("{TASKS}- [ ] T9 again\n"),
            ),
            (&format!("{DIR}/gm-review.jsonl"), rows),
        ],
    );
    let said = why(&root, &tip, &to);
    for part in [
        "specs/451-x/tasks.md:5: task id T9 is taken",
        &format!("specs/451-x/plan.md:4: `{PAGES}/0002-gone.html` - no such question file"),
        "a question for the GM is owed escalation-check, 451#0: which wall?: dispatch it, then make gm-escalated F=451",
    ] {
        assert!(said.contains(part), "{part}\n{said}");
    }
    assert!(!said.contains("0001-here"), "{said}");
    // all three stood before the next filing, which is held for none
    let next = on(&root, &[(&format!("{DIR}/note.md"), "a note\n")]);
    assert_eq!(held(&root, &to, &next).unwrap(), []);
    // the question judged on `staging`: settled for the push, and for a filing
    let judged = on(
        &root,
        &[(
            &format!("{DIR}/gm-review.jsonl"),
            &rows.replace("\"owed\"", "\"kept\""),
        )],
    );
    git(&root, &["update-ref", "refs/heads/staging", &judged]);
    assert!(!why(&root, &tip, &to).contains("escalation-check"));
}

// Asserts LANDING_TAKES_FINISHED_WORK.filing_holds_back.
#[test]
fn a_move_of_develop_is_not_held_for_a_spec_develop_refuses_already() {
    let (root, _) = world("held-rows-stood");
    let spec = format!("{DIR}/spec.md");
    let draft = on(&root, &[(&spec, "# Feature\n\n**Status**: Draft\n")]);
    let to = on(&root, &[(&format!("{DIR}/note.md"), "a note\n")]);
    assert_eq!(held(&root, &draft, &to).unwrap().len(), 1);
    assert_eq!(newly(&root, &draft, &to).unwrap(), []);
    // refused there for its Affects line alone, the verdict then taken out: another reason, the move's own
    let no_line = SPEC.replace("**Affects**: tooling\n", "");
    put(
        &root,
        ".tooling/affects.json",
        "{\"tags\": {\"tooling\": {\"stage\": \"hamlet\"}}}\n",
    );
    let bare = on(&root, &[(&spec, &no_line)]);
    let worse = on(&root, &[(&spec, &no_line.replace("FAITHFUL", "BLOCKED"))]);
    let held = newly(&root, &bare, &worse).unwrap();
    let ok = held.len() == 1 && held[0].why.contains("records no FAITHFUL");
    assert!(ok, "{held:?}");
}
