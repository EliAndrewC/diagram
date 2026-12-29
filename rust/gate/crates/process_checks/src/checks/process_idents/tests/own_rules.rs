// `--delta` writing a decision's rule bare in that decision's own changed files, where the whole check would refuse the full form.

use std::os::unix::fs::PermissionsExt;
use std::path::Path;

use karo_os::tempdir::TempDir;

use super::super::DIR;
use super::layouts::new_ident;
use super::{refused, run};
use crate::checks::tests::{based, commit, held as repo, put};

const CARD: &str =
    "the rule's summary\n\n- `carries`: `make carry` in its tree.\n- `carries_on`: the rest.\n";
const WHY: &str = "docs/process/NEW_RULE/why.md";

// A tree whose base holds `NEW_RULE`, its card naming two rules, one the other's opening.
fn based_card(tag: &str) -> TempDir {
    let root = repo(tag);
    new_ident(&root, "NEW_RULE");
    put(&root, &format!("{DIR}/NEW_RULE/CLAUDE.md"), CARD);
    assert_eq!(run(&root, &["--refs", "NEW_RULE"]).code, 0);
    commit(&root);
    based(&root);
    root
}

fn read(root: &Path, rel: &str) -> String {
    std::fs::read_to_string(root.join(rel)).unwrap()
}

#[test]
fn the_delta_form_writes_a_rule_bare_in_its_own_decision_s_changed_files() {
    // Asserts DECISION_FILES_HELD_TO_FORMAT.reviewed_by_another.
    let root = based_card("pi-own-bare");
    let patch = format!("{DIR}/NEW_RULE/measurements/2026-12-25/trial/tried.patch");
    put(&root, &patch, "+// NEW_RULE.carries\n");
    put(&root, "docs/elsewhere.md", "Held by `NEW_RULE.carries`.\n");
    put(
        &root,
        WHY,
        "Why.\n\n- `NEW_RULE.carries_on` after `NEW_RULE.carries`, in `why.md`.\n",
    );
    refused(&run(&root, &[]), "names NEW_RULE.carries in its own");
    let out = run(&root, &["--delta"]);
    assert_eq!(out.code, 0, "{}", out.stderr);
    let said =
        format!("check-process-idents: written: {WHY} (its own decision's rules, now bare, or a why.md's task ids in parentheses, cut)\n");
    assert!(out.stdout.contains(&said), "{}", out.stdout);
    assert_eq!(
        read(&root, WHY),
        "Why.\n\n- `carries_on` after `carries`, in `why.md`.\n"
    );
    // outside the decision, and in a measurement as its run saved it, the full form stands
    assert_eq!(read(&root, &patch), "+// NEW_RULE.carries\n");
    assert!(read(&root, "docs/elsewhere.md").contains("NEW_RULE.carries"));
    // a second run finds nothing to write there
    let again = run(&root, &["--delta"]);
    assert!(!again.stdout.contains(WHY), "{}", again.stdout);
}

#[test]
fn a_rule_the_card_does_not_name_and_a_citation_are_left_for_a_person() {
    // Asserts DECISION_FILES_HELD_TO_FORMAT.reviewed_by_another.
    let root = based_card("pi-own-left");
    let text = "Why.\n\n`NEW_RULE.carried`\n<!-- PROCESS: NEW_RULE.carries -->\n";
    put(&root, WHY, text);
    let out = run(&root, &["--delta"]);
    refused(&out, "why.md:3 names NEW_RULE.carried, no rule of NEW_RULE");
    refused(&out, "why.md:4 names NEW_RULE.carries in its own");
    assert_eq!(read(&root, WHY), text);
}

#[test]
fn a_file_deleted_is_passed_over_and_one_that_cannot_be_written_is_said() {
    // Asserts DECISION_FILES_HELD_TO_FORMAT.reviewed_by_another.
    let root = based_card("pi-own-unwritten");
    let gone = format!("{DIR}/NEW_RULE/gone.md");
    put(&root, WHY, "`NEW_RULE.carries`\n");
    let at = root.join(WHY);
    std::fs::set_permissions(&at, std::fs::Permissions::from_mode(0o444)).unwrap();
    let changed = [gone, WHY.to_owned()];
    let e = super::super::own_rules::settle(&root, &changed).unwrap_err();
    assert!(e.starts_with(&format!("{WHY}: ")), "{e}");
    refused(&run(&root, &["--delta"]), &e);
}

// Would catch a sentence left with a stray space, a doubled stop or an empty line where the ids stood, and an id cut from other files.
#[test]
fn parentheses_of_task_ids_alone_are_cut_from_a_changed_why() {
    // Asserts DECISION_FILES_HELD_TO_FORMAT.reviewed_by_another.
    let root = based_card("pi-own-ids");
    put(
        &root,
        WHY,
        "Why (S2281). It reads (461 T148, S12 and F461.T9) once.\n- a, as\n  the first had read\n  (S2430).\n- b was so\n  (S2546). Then c\n  (S7) d (S8)",
    );
    let card = format!("{DIR}/NEW_RULE/CLAUDE.md");
    let said = CARD.replace("the rest.", "the rest (S2281).");
    put(&root, &card, &said);
    refused(&run(&root, &[]), "why.md:1: the task id S2281");
    let out = run(&root, &["--delta"]);
    assert_eq!(out.code, 0, "{}", out.stderr);
    assert_eq!(
        read(&root, WHY),
        "Why. It reads once.\n- a, as\n  the first had read.\n- b was so.\n  Then c\n  d"
    );
    assert_eq!(read(&root, &card), said);
}

// Would catch a cut that takes words with it, or that joins a paragraph to the one before.
#[test]
fn a_task_id_beside_other_words_is_left_for_a_person() {
    // Asserts DECISION_FILES_HELD_TO_FORMAT.reviewed_by_another.
    let root = based_card("pi-own-id-words");
    let text = "Why (measured by S2281).\n\n(S12) S13 ran it, `S14 (S15 too)`.\n";
    put(&root, WHY, text);
    let out = run(&root, &["--delta"]);
    refused(&out, "why.md:1: the task id S2281");
    refused(&out, "why.md:3: the task id S12");
    assert_eq!(read(&root, WHY), text);
}
