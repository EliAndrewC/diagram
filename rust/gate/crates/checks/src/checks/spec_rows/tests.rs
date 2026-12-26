// The three rows asked of a copy of a feature directory - what a move brings said, what stood before not.

use std::path::Path;

use l7r_gate_core::ci::fixtures::{put, scratch};

use super::brought;

const DIR: &str = "specs/open/features/300-x";

// A copy holding the feature's spec, `plan` its plan, and the record's one question.
fn copy(tag: &str, plan: &str) -> l7r_os::tempdir::TempDir {
    let dir = scratch(tag);
    put(&dir, &format!("{DIR}/spec.md"), "# Spec\n");
    put(&dir, &format!("{DIR}/plan.md"), plan);
    put(&dir, "research/contents.json", "{\"sections\": []}\n");
    put(&dir, "research/questions/0001-here.html", "");
    dir
}

fn said(now: &str, then: &str) -> Vec<String> {
    let [now, then] = [copy("spec-rows-now", now), copy("spec-rows-then", then)];
    let [now, then]: [&Path; 2] = [&now, &then];
    brought(now, then, DIR)
}

// Asserts RESEARCH_POINTER_NAMES_FRAGMENT.asked_before_main.
#[test]
fn each_row_s_new_finding_is_said_at_its_path_in_the_tree() {
    let clean = "# Plan\n\n### T01 (a)\n\nsee research/questions/0001-here.html\n";
    assert_eq!(said(clean, ""), [""; 0]);
    let twice = format!("{clean}\n### T02 (<why: the finding or measurement that files it>)\n\nx\n\n### T01 (b)\n\n### T02 (b)\n");
    let found = said(&twice, clean);
    let stands = "specs/open/features/300-x/plan.md:13: task T02's plan section stands twice";
    let one = found.len() == 1 && found[0].starts_with(stands);
    assert!(one, "{found:?}");
    let gone = format!("{clean}research/questions/0002-gone.html\n");
    assert_eq!(
        said(&gone, clean),
        ["specs/open/features/300-x/plan.md:6: `research/questions/0002-gone.html` - no such question file"]
    );
    let [open, mid, close] = ["<", "=", ">"].map(|c| c.repeat(7));
    let conflict = format!("{clean}{open} HEAD\na\n{mid}\nb\n{close} other\n");
    assert_eq!(
        said(&conflict, clean),
        ["specs/open/features/300-x/plan.md: carries an unresolved merge conflict"]
    );
    // each stood before the move, whatever line it stands on now
    for held in [&twice, &gone, &conflict] {
        let moved = held.replacen("# Plan\n", "# Plan\n\nmore\n", 1);
        assert_eq!(said(&moved, held), [""; 0]);
    }
}

#[test]
fn a_copy_with_no_record_is_asked_no_pointer() {
    let dir = scratch("spec-rows-no-record");
    put(
        &dir,
        &format!("{DIR}/plan.md"),
        "research/questions/0002-gone.html\n",
    );
    assert_eq!(brought(&dir, &dir.join("none"), DIR), [""; 0]);
}
