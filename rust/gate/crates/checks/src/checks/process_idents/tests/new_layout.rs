//! The new layout held to the GM's review of 2026-12-09 (feature 483 T06; spec US5 scenarios 3, 7, 10 and 11, FR-016, FR-018,
//! SC-011; plan D2 and D5 as amended): a new-layout ident is refused where `measurements/results/` holds no run, where its
//! `self_assessment` is `{"none": ...}`, or where CLAUDE.md's first line is not its summary alone; an old-layout ident's none and
//! its `measurements/<date>/<unit>/` pass as before (FR-001).

use super::super::DIR;
use super::layouts::{new_ident, new_json, NEW_SUMMARY};
use super::{ident, refused, run, GOOD};
use crate::checks::tests::{put, repo};

/// The refusal of a new-layout ident with no run.
const NO_RUN: &str = "NEW_RULE/measurements/results/ holds no run - a new-layout ident keeps each run of its measure in a directory of its own there, named for its UTC time (measurements/results/YYYY-MM-DDTHH-MM-SSZ/), holding the run's data and its commands as run (483 plan D2)";

#[test]
fn a_new_layout_ident_with_a_run_a_measure_and_its_summary_first_passes() {
    let root = repo("pi-new-pass");
    new_ident(&root, "NEW_RULE");
    // an old-layout ident's none and its dated measurement units pass as before (FR-001)
    ident(&root, "OLD_RULE", GOOD);
    put(
        &root,
        &format!("{DIR}/OLD_RULE/measurements/2026-11-29/unit/results.md"),
        "a unit\n",
    );
    let out = run(&root, &[]);
    assert_eq!(out.code, 0, "{}", out.stderr);
}

#[test]
fn a_new_layout_ident_with_no_run_under_results_is_refused() {
    // no measurements/ at all
    let root = repo("pi-new-norun");
    new_ident(&root, "NEW_RULE");
    std::fs::remove_dir_all(root.join(format!("{DIR}/NEW_RULE/measurements"))).unwrap();
    refused(&run(&root, &[]), NO_RUN);
    // a measurements/ holding a tool and its CLAUDE.md, and results/ holding a file but no run's directory
    put(
        &root,
        &format!("{DIR}/NEW_RULE/measurements/CLAUDE.md"),
        "a tool\n",
    );
    put(
        &root,
        &format!("{DIR}/NEW_RULE/measurements/results/stray.tsv"),
        "x\n",
    );
    let out = run(&root, &[]);
    refused(&out, NO_RUN);
    assert!(out.stderr.contains("1 problem(s)"), "{}", out.stderr);
    // a run's directory under results/ answers it
    put(
        &root,
        &format!("{DIR}/NEW_RULE/measurements/results/2026-12-09T08-13-54Z/counts.tsv"),
        "x\n",
    );
    assert_eq!(run(&root, &[]).code, 0);
}

#[test]
fn a_new_layout_ident_whose_self_assessment_is_none_is_refused() {
    let root = repo("pi-new-none");
    new_ident(&root, "NEW_RULE");
    let mut v: serde_json::Value = serde_json::from_str(&new_json()).unwrap();
    v["self_assessment"] = serde_json::json!({"none": "no procedure yet"});
    put(&root, &format!("{DIR}/NEW_RULE/ident.json"), &v.to_string());
    let out = run(&root, &[]);
    refused(&out, "NEW_RULE's self_assessment is none - a new-layout ident names how it is measured, a list of {\"kind\": \"tool\" | \"checklist\" | \"reviewer\", \"what\": \"...\"}, each run of it under measurements/results/ (483 plan D2)");
    assert!(out.stderr.contains("1 problem(s)"), "{}", out.stderr);
}

#[test]
fn a_new_layout_card_not_opening_with_the_summary_alone_is_refused() {
    let root = repo("pi-new-card");
    new_ident(&root, "NEW_RULE");
    let says = format!("{DIR}/NEW_RULE/CLAUDE.md's first line is not its summary alone - open it with the summary as a plain line, no # and no ident: {NEW_SUMMARY}");
    for first in [
        format!("# NEW_RULE - {NEW_SUMMARY}"),
        format!("# {NEW_SUMMARY}"),
        format!("{NEW_SUMMARY} and more"),
        String::new(),
    ] {
        put(
            &root,
            &format!("{DIR}/NEW_RULE/CLAUDE.md"),
            &format!("{first}\n\nThe rule.\n"),
        );
        refused(&run(&root, &[]), &says);
    }
    // white space around the summary is no difference
    put(
        &root,
        &format!("{DIR}/NEW_RULE/CLAUDE.md"),
        &format!("{NEW_SUMMARY}  \n\nThe rule.\n"),
    );
    assert_eq!(run(&root, &[]).code, 0);
}

#[test]
fn each_of_the_three_refusals_is_said_at_once() {
    let root = repo("pi-new-all");
    new_ident(&root, "NEW_RULE");
    std::fs::remove_dir_all(root.join(format!("{DIR}/NEW_RULE/measurements"))).unwrap();
    let mut v: serde_json::Value = serde_json::from_str(&new_json()).unwrap();
    v["self_assessment"] = serde_json::json!({"none": "no procedure yet"});
    put(&root, &format!("{DIR}/NEW_RULE/ident.json"), &v.to_string());
    put(&root, &format!("{DIR}/NEW_RULE/CLAUDE.md"), "# A title\n");
    let out = run(&root, &[]);
    assert!(out.stderr.contains("3 problem(s)"), "{}", out.stderr);
}
