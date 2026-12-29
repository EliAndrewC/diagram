// The rows asked of a copy of a feature directory - what a move brings said, what stood before not, and the project's own row its
// program's to answer.

use std::path::Path;

use karo_gate_core::ci::fixtures::{put, scratch};

use super::{brought, NAMES};

const DIR: &str = "specs/open/features/300-x";

// A copy holding the feature's spec, and `plan` its plan.
fn copy(tag: &str, plan: &str) -> karo_os::tempdir::TempDir {
    let dir = scratch(tag);
    put(&dir, &format!("{DIR}/spec.md"), "# Spec\n");
    put(&dir, &format!("{DIR}/plan.md"), plan);
    dir
}

// A tree whose project lists the script `body` as its `spec-rows`.
fn project(tag: &str, body: &str) -> karo_os::tempdir::TempDir {
    let tree = scratch(tag);
    let list = karo_project::listed::file("checks");
    put(&tree, &list, "spec-rows = \"./rows.sh\"\n");
    let script = format!("#!/bin/sh\n{body}\n");
    karo_gate_core::write_executable(&tree.join("rows.sh"), &script);
    tree
}

fn said(tree: &Path, now: &str, then: &str) -> Vec<String> {
    let [now, then] = [copy("spec-rows-now", now), copy("spec-rows-then", then)];
    let [now, then]: [&Path; 2] = [&now, &then];
    brought(tree, now, then, DIR)
}

// Asserts SPEC_LINTED_BEFORE_REVIEW.landed_spec_delta.
#[test]
fn each_row_s_new_finding_is_said_at_its_path_in_the_tree() {
    let none = scratch("spec-rows-no-project");
    let clean = "# Plan\n\n### T01 (a)\n\nx\n";
    assert_eq!(said(&none, clean, ""), [""; 0]);
    let twice = format!("{clean}\n### T02 (<why: the finding or measurement that files it>)\n\nx\n\n### T01 (b)\n\n### T02 (b)\n");
    let found = said(&none, &twice, clean);
    let stands = "specs/open/features/300-x/plan.md:13: task T02's plan section stands twice";
    let one = found.len() == 1 && found[0].starts_with(stands);
    assert!(one, "{found:?}");
    let [open, mid, close] = ["<", "=", ">"].map(|c| c.repeat(7));
    let conflict = format!("{clean}{open} HEAD\na\n{mid}\nb\n{close} other\n");
    assert_eq!(
        said(&none, &conflict, clean),
        ["specs/open/features/300-x/plan.md: carries an unresolved merge conflict"]
    );
    // each stood before the move, whatever line it stands on now
    for held in [&twice, &conflict] {
        let moved = held.replacen("# Plan\n", "# Plan\n\nmore\n", 1);
        assert_eq!(said(&none, &moved, held), [""; 0]);
    }
}

// Catches the project's row asked with other words, or its finding lost or said again where it stood before.
// Asserts RESEARCH_POINTER_NAMES_FRAGMENT.asked_before_main.
#[test]
fn the_project_s_row_is_its_program_s_to_answer() {
    // names each line of the plan that holds `gone`, and answers only where the names file is the copy's own
    let body = format!("[ \"$3\" = \"$1/{NAMES}\" ] || exit 9\ncd \"$1\" || exit 9\ngrep -Hn gone \"$2/plan.md\" && exit 1\nexit 0");
    let tree = project("spec-rows-listed", &body);
    assert_eq!(said(&tree, "# Plan\n", ""), [""; 0]);
    let now = "# Plan\n\nx gone\ny gone\n";
    assert_eq!(
        said(&tree, now, "y gone\n"),
        ["specs/open/features/300-x/plan.md:3:x gone"]
    );
}

// Catches a program that judged nothing taken as passed: one that fails alike for both copies would cancel its own words.
// Asserts MISSING_SETTINGS_RECORD_SAID.program_unstarted_said.
#[test]
fn a_program_with_no_answer_is_said_whatever_stood_before() {
    let ask = |body: &str| said(&project("spec-rows-no-answer", body), "x\n", "x\n");
    let none = "the project's `spec-rows` gave no answer: ";
    for (body, why) in [
        (
            "echo 'usage: a' >&2\necho b >&2\nexit 2",
            "exit 2, 0 findings: usage: a b",
        ),
        ("exit 1", "exit 1, 0 findings: "),
        ("echo a; exit 0", "exit 0, 1 findings: "),
    ] {
        assert_eq!(ask(body), [format!("{none}{why}").trim_end()], "{body}");
    }
    let unbuilt = ask("echo 'not built' >&2; exit 75");
    let held = unbuilt.len() == 1 && unbuilt[0].starts_with(none);
    assert!(held && unbuilt[0].contains("not built"), "{unbuilt:?}");
    // it answered for the copy as it is, and not for the one before: the finding is not cancelled
    let body = "case \"$1\" in *now*) echo a; exit 1;; esac\nexit 2";
    assert_eq!(ask(body).len(), 2);
}
