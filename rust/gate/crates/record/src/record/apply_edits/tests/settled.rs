// Only a factual round owes other checks again, and a settled choice stays settled. A wording round's EDITs settle every unit
// they alone moved that was answered before them, whatever its check; a factual round's leave those owed; an EDIT putting back
// the words an earlier round's EDIT replaced is refused before it is applied, unless it states the factual error with its
// evidence.

use std::collections::HashSet;
use std::path::Path;

use karo_gate_core::ci::fixtures::put;
use karo_gate_core::record::testkit::{PAGE, WELL};

use super::super::round::{between, Round};
use super::{assemblable, blocks, edit, page, run};
use crate::record::owed::{self, answers};

// A record with every kind of owed edit, an assembled registry, and every modal-accuracy unit answered where it stands.
fn answered(tag: &str) -> karo_os::tempdir::TempDir {
    let root = karo_gate_core::record::testkit::held(tag);
    karo_gate_core::record::testkit::edit_everything(&root);
    assemblable(&root);
    let store = answers::store_in(&karo_text::env::Rooted::with(&*root, &[]));
    for (slug, fp) in owed::fingerprints(&root, &["modal-accuracy".to_owned()]).unwrap() {
        answers::write_answer(&store, &slug, &fp, "0 findings", None).unwrap();
    }
    root
}

#[test]
fn a_wording_round_settles_a_later_check_s_answered_unit() {
    let root = answered("apply-edits-wording");
    let form = run(
        &root,
        &format!(
            "modal-form: Well - 1 finding (1 FIX)\n{}",
            edit(WELL, "It is deep.", Some("It is a deep one."))
        ),
        &[],
    );
    assert!(
        form.stdout.contains(
            "modal-accuracy:hamlet/well: settled with its answer - a wording round's EDITs alone moved it, no fact changed (451 T188)"
        ),
        "{}",
        form.stdout
    );
}

#[test]
fn a_factual_round_does_not_settle_a_later_check_s_answered_unit() {
    let root = answered("apply-edits-factual");
    let truth = run(
        &root,
        &format!(
            "modal-depiction: well - 1 finding\nunit: modal-depiction:hamlet/well x\n{}",
            edit(WELL, "Drawn round.", Some("Drawn as a ring.")).replacen(
                "EDIT ",
                "EDIT (TRUTH) ",
                1
            )
        ),
        &[],
    );
    assert!(!truth.stdout.contains("451 T188"), "{}", truth.stdout);
}

// The check state of `root` holding one returned record-format round whose reply is `reply`.
fn state_with(root: &Path, reply: &str) {
    put(root, ".git/check-replies/r1.md", reply);
    let state = serde_json::json!({"dispatches": {"toolu_r1": {
        "check": "record-format", "subjects": ["q:0094"], "state": "answered", "t": 1.0,
        "reply": root.join(".git/check-replies/r1.md").to_string_lossy(),
    }}});
    put(root, ".git/checks-open.json", &state.to_string());
}

#[test]
fn an_edit_putting_back_what_an_earlier_round_replaced_is_refused_unless_it_states_the_fact() {
    let root = karo_gate_core::record::testkit::held("apply-edits-reversal");
    let was = "More here.";
    let now = "More words here.";
    std::fs::write(root.join(PAGE), page(&root).replace(was, now)).unwrap();
    state_with(
        &root,
        &format!("record-format: 0094 - 1\n{}", edit(PAGE, was, Some(now))),
    );
    let back = format!("record-style: 0094 - 1\n{}", edit(PAGE, now, Some(was)));
    let refused = run(&root, &back, &[]);
    assert!(
        refused.stdout.contains(
            "REFUSED - it puts back the words an earlier record-format round's EDIT replaced"
        ),
        "{}",
        refused.stdout
    );
    assert!(refused.stdout.contains("REVERSES round <n>:"));
    assert_eq!(refused.code, 1);
    assert!(page(&root).contains(now));
    // a wording check's finding cannot reverse a settled choice, its evidence or not
    let styled = format!(
        "record-style: 0094 - 1\nREVERSES round 1: the old words were right - evidence: \"the page reads more here\"\n{}",
        edit(PAGE, now, Some(was))
    );
    assert_eq!(run(&root, &styled, &[]).code, 1);
    // a factual finding naming its error but no evidence is still refused
    let bare = format!(
        "quote-check: 0094 - 1\nREVERSES round 1: the source says so\n{}",
        edit(PAGE, now, Some(was))
    );
    assert!(run(&root, &bare, &[])
        .stdout
        .contains("REFUSED - it puts back"));
    let stated = format!(
        "quote-check: 0094 - 1\nREVERSES round 1: round 1 dropped a fact the source states - evidence: \"more here\", research/questions/0094-trade.html\n{}",
        edit(PAGE, now, Some(was))
    );
    let applied = run(&root, &stated, &[]);
    assert!(!applied.stdout.contains("REFUSED"), "{}", applied.stdout);
    assert!(page(&root).contains(was));
}

#[test]
fn an_edit_that_puts_back_nothing_and_a_tree_with_no_check_state_are_let_through() {
    let root = karo_gate_core::record::testkit::held("apply-edits-no-state");
    let fresh = run(
        &root,
        &format!(
            "record-format: 0094 - 1\n{}",
            edit(PAGE, "More here.", Some("More words here."))
        ),
        &[],
    );
    assert!(!fresh.stdout.contains("REFUSED"), "{}", fresh.stdout);
    state_with(&root, "record-format: 0094 - 0 findings\n");
    let other = run(
        &root,
        &format!(
            "record-format: 0094 - 1\n{}",
            edit(PAGE, "More words here.", Some("More here, now."))
        ),
        &[],
    );
    assert!(!other.stdout.contains("REFUSED"), "{}", other.stdout);
    // the round's own reply, kept in the state as it returned, is no earlier round of itself
    let own = format!(
        "record-format: 0094 - 1\n{}",
        edit(PAGE, "More here, now.", Some("More here."))
    );
    state_with(&root, &own);
    assert!(!run(&root, &own, &[]).stdout.contains("REFUSED"));
}

// `answered`'s record with its record-format unit answered too, where it stands.
fn format_answered(tag: &str) -> karo_os::tempdir::TempDir {
    let root = answered(tag);
    let store = answers::store_in(&karo_text::env::Rooted::with(&*root, &[]));
    let rec = owed::read_at(&root, None, Some(&std::collections::HashSet::new())).unwrap();
    let unit = "record-format:0094";
    let fp = karo_maps_record::units::fingerprint(&rec, unit);
    answers::write_answer(&store, unit, &fp, "0 findings", None).unwrap();
    root
}

// An EDIT of links, a wording one.
fn links(path: &str, old: &str, new: &str) -> String {
    edit(path, old, Some(new)).replacen("EDIT ", "EDIT (LINKS) ", 1)
}

// An EDIT of a truth, a factual one.
fn truth(path: &str, old: &str, new: &str) -> String {
    edit(path, old, Some(new)).replacen("EDIT ", "EDIT (TRUTH) ", 1)
}

#[test]
fn in_a_mixed_round_a_unit_only_its_wording_edits_moved_settles() {
    let root = format_answered("apply-edits-mixed");
    let mixed = run(
        &root,
        &format!(
            "modal-depiction: well - 2 findings\n{}{}",
            truth(WELL, "Drawn round.", "Drawn as a ring."),
            links(PAGE, "More here.", "More here, too.")
        ),
        &[],
    );
    assert!(
        mixed.stdout.contains(
            "record-format:0094: settled with its answer - a wording round's EDITs alone moved it"
        ),
        "{}",
        mixed.stdout
    );
    assert!(page(&root).contains("More here, too.") && mixed.code == 0);
}

#[test]
fn in_a_mixed_round_a_unit_a_factual_edit_moved_does_not_settle() {
    let root = format_answered("apply-edits-mixed-factual");
    let factual = run(
        &root,
        &format!(
            "modal-depiction: well - 2 findings\n{}{}",
            links(WELL, "Drawn round.", "Drawn as a ring."),
            truth(PAGE, "More here.", "More here, too.")
        ),
        &[],
    );
    assert!(
        !factual.stdout.contains("record-format:0094: settled"),
        "{}",
        factual.stdout
    );
}

// The check state of `root` holding round `r1` with `reply`, the files its EDITs name noted as `edited` (none: a round returned
// before the list was kept).
fn state_noting(root: &Path, reply: &str, edited: Option<&[&str]>) {
    state_with(root, reply);
    let path = root.join(".git/checks-open.json");
    let mut state: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
    if let Some(files) = edited {
        state["dispatches"]["toolu_r1"]["edited"] = serde_json::json!(files);
    }
    std::fs::write(path, state.to_string()).unwrap();
}

// 502 T83: only the rounds that edited one of the report's files are read - known here by a reply that WOULD refuse the edit, passed
// over because the dispatch's own list names another file - and a round of the file, or one with no list, still refuses.
#[test]
fn only_the_rounds_of_the_report_s_own_files_are_read_and_those_still_refuse() {
    let root = karo_gate_core::record::testkit::held("apply-edits-bearing");
    let (was, now) = ("More here.", "More words here.");
    std::fs::write(root.join(PAGE), page(&root).replace(was, now)).unwrap();
    let round = format!("record-format: 0094 - 1\n{}", edit(PAGE, was, Some(now)));
    let back = format!("record-style: 0094 - 1\n{}", edit(PAGE, now, Some(was)));
    for files in [Some(&[PAGE][..]), Some(&[WELL, PAGE][..]), None] {
        state_noting(&root, &round, files);
        let out = run(&root, &back, &[]).stdout;
        assert!(out.contains("REFUSED - it puts back"), "{files:?}: {out}");
    }
    // a round whose reply names the page but edits another file refuses nothing on the page
    let other = format!("modal-form: Well, {PAGE}\n{}", edit(WELL, was, Some(now)));
    state_noting(&root, &other, None);
    let out = run(&root, &back, &[]).stdout;
    assert!(!out.contains("REFUSED"), "{out}");
    std::fs::write(root.join(PAGE), page(&root).replace(was, now)).unwrap();
    state_noting(&root, &round, Some(&[WELL]));
    let out = run(&root, &back, &[]).stdout;
    assert!(!out.contains("REFUSED"), "{out}");
    assert!(page(&root).contains(was));
}

// A reading that fails between a mixed round's two passes shows nothing of which pass moved a unit: one the factual EDIT may have
// moved stays owed, and the round says why. Where the reading holds, the same unit moved before it settles.
#[test]
fn a_reading_that_fails_between_the_passes_leaves_another_check_s_unit_owed() {
    let root = format_answered("apply-edits-mixed-unread");
    let root = karo_text::env::Rooted::with(&*root, &[]);
    let report = format!(
        "modal-depiction: well - 2 findings\n{}{}",
        links(WELL, "Drawn round.", "Drawn as a ring."),
        truth(PAGE, "More here.", "More here, too.")
    );
    let found = blocks(&report);
    let mut round = Round::read(&root, &report, &found, &HashSet::new()).unwrap();
    let moved = page(&root).replace("More here.", "More here, too.");
    std::fs::write(root.join(PAGE), moved).unwrap();
    let mut said = String::new();
    round.mid = between(Err("the store went away".to_owned()), &mut said);
    let settled = round.settle(&root).unwrap().join("\n");
    assert!(
        !settled.contains("record-format:0094: settled"),
        "{settled}"
    );
    assert!(
        said.contains("could not read the units between the round's wording and factual EDITs (ValueError: the store went away)"),
        "{said}"
    );
    let read = owed::fingerprints(&root, &["record-format".to_owned()]).unwrap();
    round.mid = between(Ok(read.into_iter().collect()), &mut said);
    let settled = round.settle(&root).unwrap().join("\n");
    assert!(settled.contains("record-format:0094: settled"), "{settled}");
}
