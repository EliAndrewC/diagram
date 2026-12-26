// The decisions' generated `refs.json` lists in an eject's commits: written again beside the record that stays, never taken for a
// hand-in's own work, and written again with each hand-in carried back.

use l7r_gate_core::ci::fixtures::{git, put};
use l7r_gate_process_checks::checks::process_idents::{refs_stand, regenerate_refs};

use super::super::{eject, Back, Ejected};
use super::{World, NOW, STAGING};

const REFS: &str = "docs/process/HELD_RULE/refs.json";
const NOTES: &str = "docs/notes.md";
// The month file the change newly makes.
const NEW: &str = ".tooling/logs/review-ledger/2026-12.md";

// A world with one decision, its list written unless `bare`.
fn world(tag: &str, bare: bool) -> World {
    let files = [
        ("docs/process/HELD_RULE/CLAUDE.md", "the summary\n"),
        ("docs/process/HELD_RULE/why.md", "Why.\n"),
        (NOTES, "The quick brown fox jumps.\n"),
    ];
    let w = World::new(tag, &files);
    if !bare {
        listed(&w, "the list", &[]);
    }
    w
}

// `files` committed on `staging`'s tip with the decision's list written for them, as a hand-in commits it.
fn listed(w: &World, subject: &str, files: &[(&str, &str)]) -> String {
    git(&w.tree, &["checkout", "-q", "--detach", STAGING]);
    for (rel, text) in files {
        put(&w.tree, rel, text);
    }
    git(&w.tree, &["add", "-A"]);
    regenerate_refs(&w.tree, &["HELD_RULE"]).unwrap();
    w.on_staging(subject, &[])
}

// Whether the decision's list at `rev` is the one its generator writes there, and the list.
fn list_at(w: &World, rev: &str) -> (bool, String) {
    git(&w.tree, &["checkout", "-q", "--detach", rev]);
    let list = w.at(rev, REFS).unwrap_or_default();
    (refs_stand(&w.tree, "HELD_RULE"), list)
}

// The ledger file the ejected hand-in newly made stays and names a decision, so the list that the revert took back holds it. Ejected
// again, the change is settled: the lists its revert touches are no work left to take out. Would catch the list left as it was before
// the change, which `check process-idents` refuses on `staging`.
// Asserts DECISION_FILES_HELD_TO_FORMAT.touched_lists_alone.
// Asserts RED_CHANGE_TAKEN_OFF_STAGING.ejected_by_revert.
#[test]
fn a_list_the_revert_takes_back_is_written_again_for_the_ledger_file_that_stays() {
    let w = world("eject-lists", false);
    let files = [("rust/c.rs", "fn c() {}\n"), (NEW, "| HELD_RULE |\n")];
    let c = listed(&w, "451 T2: c", &files);
    let Ok(Ejected::Reverted { revert, .. }) = eject(&w.tree, NOW, &w.ejection(&c)) else {
        panic!("the change is reverted");
    };
    assert_eq!(w.at(&revert, "rust/c.rs"), None);
    let (stands, list) = list_at(&w, &revert);
    assert!(stands && list.contains(NEW), "{list}");
    let again = eject(&w.tree, NOW, &w.ejection(&c));
    let revert = Some(revert);
    assert_eq!(again, Ok(Ejected::Settled { revert }));
}

// A change of the record and its list alone has nothing to take out: the list is written back as the tip has it, and an empty commit
// would fail in git.
// Asserts DECISION_FILES_HELD_TO_FORMAT.touched_lists_alone.
// Asserts RED_CHANGE_TAKEN_OFF_STAGING.ejected_by_revert.
#[test]
fn a_change_of_the_ledger_and_its_list_alone_has_nothing_to_revert() {
    let w = world("eject-lists-record", false);
    let c = listed(&w, "451 T2: c", &[(NEW, "| HELD_RULE |\n")]);
    let got = eject(&w.tree, NOW, &w.ejection(&c)).unwrap_err();
    assert!(got.contains("changes nothing outside the record"), "{got}");
    assert_eq!(w.staging(), c);
}

// The revert writes a list its change never changed: that is no reach into another hand-in's file, so the change is still reverted.
// Asserts DECISION_FILES_HELD_TO_FORMAT.touched_lists_alone.
// Asserts RED_CHANGE_TAKEN_OFF_STAGING.ejected_by_revert.
#[test]
fn a_list_the_change_never_wrote_is_written_and_stops_no_revert() {
    let w = world("eject-lists-foreign", true);
    w.on_staging("451 T1: cites", &[(NOTES, "By HELD_RULE.\n")]);
    let c = w.on_staging("451 T2: c", &[(NOTES, "Still by HELD_RULE.\n")]);
    let Ok(Ejected::Reverted { revert, .. }) = eject(&w.tree, NOW, &w.ejection(&c)) else {
        panic!("the change is reverted");
    };
    let (stands, list) = list_at(&w, &revert);
    assert!(stands && list.contains(NOTES), "{list}");
}

// A later hand-in reverted with the change and carried back. It took out a file's first naming of the decision, and its own list kept
// the file for the second naming, the change's; so no line of that list came with it, and none would conflict. Would catch the list
// left naming a file that names the decision no more.
// Asserts DECISION_FILES_HELD_TO_FORMAT.touched_lists_alone.
// Asserts RED_CHANGE_TAKEN_OFF_STAGING.later_work_carried_back.
#[test]
fn a_hand_in_carried_back_has_its_list_written_on_the_tip_it_comes_back_to() {
    const CITES: &str = "docs/cites.md";
    let w = world("eject-lists-carried", false);
    let cites = |first: &str, last: &str| format!("{first}\n1\n2\n3\n4\n5\n6\n7\n8\n{last}\n");
    listed(&w, "451 T1", &[(CITES, &cites("By HELD_RULE.", "end"))]);
    let files = [
        (NOTES, "The slow brown fox jumps.\n"),
        (CITES, &cites("By HELD_RULE.", "And HELD_RULE.")),
        (NEW, "| HELD_RULE |\n"),
    ];
    let c = listed(&w, "451 T2: c", &files);
    let files = [
        (NOTES, "The slow brown fox leaps.\n"),
        (CITES, &cites("By none.", "And HELD_RULE.")),
    ];
    let l = listed(&w, "451 T3: l", &files);
    let Ok(Ejected::Reverted { revert, with, .. }) = eject(&w.tree, NOW, &w.ejection(&c)) else {
        panic!("the change is reverted");
    };
    let new = w.staging();
    let back = Back::Carried {
        old: l,
        new: new.clone(),
    };
    assert_eq!(with, [back]);
    for (rev, cited) in [(&revert, true), (&new, false)] {
        let (stands, list) = list_at(&w, rev);
        assert!(stands && list.contains(NEW), "{list}");
        assert_eq!(list.contains(CITES), cited, "{list}");
    }
}
