//! The two layouts of an ident's directory (feature 483 T01; spec US3 scenarios 1-3, FR-009, SC-006; plan D2): the old, decision.md
//! beside ident.json and history.md, read as today; the new, CLAUDE.md and why.md in decision.md's place; a mix of the two, or
//! neither's decision files, refused naming both.

use std::path::Path;

use super::super::DIR;
use super::{ident, refused, run, GOOD};
use crate::checks::tests::{put, repo};

/// A new-layout ident: CLAUDE.md, ident.json, why.md and history.md.
pub(super) fn new_ident(root: &Path, name: &str) {
    put(
        root,
        &format!("{DIR}/{name}/CLAUDE.md"),
        "# NEW_RULE - the rule's summary\n\nThe rule.\n",
    );
    put(
        root,
        &format!("{DIR}/{name}/why.md"),
        "Load this file when: changing, disputing or re-measuring the rule.\n\nWhy.\n",
    );
    put(
        root,
        &format!("{DIR}/{name}/history.md"),
        "- 2026-12-08: written.\n",
    );
    put(root, &format!("{DIR}/{name}/ident.json"), GOOD);
}

#[test]
fn an_old_and_a_new_layout_ident_pass_side_by_side() {
    let root = repo("pi-layouts");
    ident(&root, "OLD_RULE", GOOD);
    new_ident(&root, "NEW_RULE");
    put(
        &root,
        &format!("{DIR}/NEW_RULE/measurements/2026-12-08/unit/results.md"),
        "a unit\n",
    );
    let out = run(&root, &[]);
    assert_eq!(out.code, 0, "{}", out.stderr);
    assert!(out.stdout.contains("2 ident(s)"), "{}", out.stdout);
}

#[test]
fn a_new_layout_ident_wants_each_of_its_files() {
    let root = repo("pi-new-files");
    new_ident(&root, "NEW_RULE");
    std::fs::remove_file(root.join(format!("{DIR}/NEW_RULE/history.md"))).unwrap();
    put(&root, &format!("{DIR}/NEW_RULE/why.md"), " \n");
    put(&root, &format!("{DIR}/NEW_RULE/notes.md"), "a stray\n");
    let out = run(&root, &[]);
    refused(&out, "NEW_RULE/ has no history.md - a new-layout ident's directory holds CLAUDE.md, ident.json, why.md and history.md (483 plan D2)");
    refused(&out, "NEW_RULE/why.md is empty");
    refused(
        &out,
        "NEW_RULE/notes.md is not one of an ident's files - CLAUDE.md, ident.json, why.md, history.md, measurements.jsonl",
    );
    assert!(!out.stderr.contains("neither layout"), "{}", out.stderr);
}

#[test]
fn a_mix_of_the_layouts_or_neither_is_refused_naming_both() {
    let root = repo("pi-mixed");
    ident(&root, "MIXED_RULE", GOOD);
    put(&root, &format!("{DIR}/MIXED_RULE/CLAUDE.md"), "# A card\n");
    ident(&root, "WHY_BESIDE_RULE", GOOD);
    put(&root, &format!("{DIR}/WHY_BESIDE_RULE/why.md"), "Why.\n");
    new_ident(&root, "HALF_RULE");
    std::fs::remove_file(root.join(format!("{DIR}/HALF_RULE/why.md"))).unwrap();
    put(&root, &format!("{DIR}/BARE_RULE/ident.json"), GOOD);
    put(
        &root,
        &format!("{DIR}/BARE_RULE/history.md"),
        "- 2026-12-08\n",
    );
    let out = run(&root, &[]);
    let both = "holds neither layout's files - decision.md, ident.json and history.md (the old layout) or CLAUDE.md, ident.json, why.md and history.md (the new), never decision.md beside CLAUDE.md or why.md (483 plan D2)";
    for name in ["MIXED_RULE", "WHY_BESIDE_RULE", "HALF_RULE", "BARE_RULE"] {
        refused(&out, &format!("{DIR}/{name}/ {both}"));
    }
    // the layout's refusal stands alone: its decision files are not refused again as unknown
    assert!(
        !out.stderr.contains("CLAUDE.md is not one of"),
        "{}",
        out.stderr
    );
    assert!(
        !out.stderr.contains("why.md is not one of"),
        "{}",
        out.stderr
    );
    assert!(!out.stderr.contains("has no decision.md"), "{}", out.stderr);
}
