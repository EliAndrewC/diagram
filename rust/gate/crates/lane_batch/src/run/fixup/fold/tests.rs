// The superseded fix-ups that the next one asked takes: those ended since the last fix-up asked, a folded one left out.

use karo_gate_core::ci::fixtures::no_repo;
use serde_json::{json, Value};

use super::super::tests::{lane, of, strings};
use super::{answered, entry_of, fold, pending, remeasured, Folded};
use crate::repairs;

fn fixup(batch: &str, repair: &str) -> Value {
    json!({"event": "fixup", "batch": batch, "repair": repair})
}

fn superseded(batch: &str) -> Value {
    json!({"event": "landed", "batch": batch, "ended": {"why": "superseded"}})
}

#[test]
fn the_fix_ups_ended_superseded_since_the_last_one_asked_are_pending_until_folded() {
    let own = |v: &[(&str, &str)]| -> Vec<(String, String)> {
        v.iter()
            .map(|(r, b)| ((*r).to_owned(), (*b).to_owned()))
            .collect()
    };
    // lane-1's ended before lane-2 asked its own: lane-2's asking clears it
    let mut lines = vec![
        fixup("lane-1", "r1"),
        superseded("lane-1"),
        fixup("lane-2", "r2"),
    ];
    assert!(pending(&lines).is_empty());
    // lane-2's ended too, and lane-3's - each its last fix-up's repair; a landed batch, or a batch ended otherwise, is none
    lines.extend([
        fixup("lane-2", "r2"),
        superseded("lane-2"),
        json!({"event": "landed", "batch": "lane-9", "landed": ["x"]}),
        json!({"event": "landed", "batch": "lane-8", "ended": {"why": "ruled"}}),
        json!({"event": "landed", "ended": {"why": "superseded"}}),
        superseded("lane-7"),
        fixup("lane-3", "r3"),
        superseded("lane-3"),
    ]);
    assert_eq!(pending(&lines), own(&[("r3", "lane-3")]));
    lines.insert(lines.len() - 2, superseded("lane-2"));
    assert_eq!(pending(&lines), own(&[("r3", "lane-3")]));
    let lines = vec![
        fixup("lane-1", "r1"),
        fixup("lane-2", "r2"),
        superseded("lane-1"),
        superseded("lane-2"),
    ];
    assert_eq!(pending(&lines), own(&[("r1", "lane-1"), ("r2", "lane-2")]));
    // a batch pending already that asks a fix-up again clears none
    let mut again = lines.clone();
    again.push(fixup("lane-2", "r4"));
    assert_eq!(pending(&again), pending(&lines));
    // a folded one is pending no more
    let mut folded = lines.clone();
    folded.push(json!({"event": "folded", "repair": "r1", "into": "r3"}));
    assert_eq!(pending(&folded), own(&[("r2", "lane-2")]));
}

// The reds a gate measures again - a crate's or a file's lint, format, test or cover-run, a guard message - are left to the next
// batch's gate; a tier review's finding, a first-pass row (though its text ends in a step's word) and an unknown form are not.
#[test]
fn a_red_a_gate_measures_is_left_and_a_finding_or_a_row_is_folded() {
    for unit in [
        "rust/gate lint",
        "rust/gate format",
        "rust/gate/crates/lane test",
        "rust/gate/crates/pages/src/runner.rs cover-run",
        "guard-message 0b50ae8fabfd0e8e discard-hooks refuse: NEW OR CHANGED, NOT REVIEWED",
    ] {
        assert!(remeasured(unit), "{unit}");
    }
    for unit in [
        "review f119 edge",
        "first-pass push-checks: the coverage of x lint",
        "lint",
        "rust/gate build",
    ] {
        assert!(!remeasured(unit), "{unit}");
    }
}

// What the `owed` line says of a fold: the commit parked, carried already, or its builder told to stop.
#[test]
fn a_fold_s_words_say_the_reds_taken_those_left_and_what_became_of_the_commit() {
    let sha = "c0ffee0123456789";
    let mut one = Folded {
        added: 0,
        left: 2,
        commit: Some(sha),
        parked: true,
    };
    assert_eq!(one.words("r1", "lane-1"), format!("fix-up r1 of batch lane-1, ended superseded, folded in (0 red(s) added; 2 a gate measures left to this batch's gate at develop's tip, which shows again each still red): its commit c0ffee0123 parked at refs/karo/fixup-ended/lane-1, off the done refs a carry spends - no carry; give this fix-up's builder it as a head start: git cherry-pick -n {sha}"));
    one.parked = false;
    one.left = 0;
    one.added = 1;
    assert_eq!(one.words("r1", "lane-1"), "fix-up r1 of batch lane-1, ended superseded, folded in (1 red(s) added): its commit c0ffee0123 stands on no done ref (carried already)");
    one.commit = None;
    assert!(one.words("r1", "lane-1").ends_with("its builder, where still at work, stops now - tell it: a hand-in of its work is parked at refs/karo/fixup-ended/lane-1 for this fix-up, never carried"));
}

// The superseded fix-up's review finding is amended into the new entry, the reds a gate measures left, and one `folded` line
// written; folded once.
#[test]
fn the_next_fix_up_takes_a_superseded_one_s_review_finding_and_leaves_its_measured_reds() {
    let t = no_repo("lane-fold");
    let l = lane(t.path());
    for (batch, units) in [
        ("lane-1", &["a.txt cover-run", "review f1 edge"][..]),
        ("lane-2", &["c.txt cover-run"]),
    ] {
        let entry = repairs::Entry {
            feature: "461-x".to_owned(),
            tasks: strings(&["T01"]),
            kind: "fixup".to_owned(),
            ejected: Vec::new(),
            batch: batch.to_owned(),
            why: "fixup".to_owned(),
            units: strings(units),
            attempt: "/a".to_owned(),
        };
        repairs::file_with(t.path(), "2026-12-02T00:00:00Z", &entry, &[]).unwrap();
    }
    for (event, line) in [
        ("fixup", fixup("lane-1", "r1")),
        ("landed", superseded("lane-1")),
    ] {
        l.append(event, &line).unwrap();
    }
    let done = json!({"event": "done", "commit": "c0ffee0123456789", "repair_of": "r1"});
    let pool = t.path().join(karo_text::names::POOL_LOG);
    std::fs::write(pool, format!("{done}\n")).unwrap();
    let said = fold(&l, "r2", "lane-2").unwrap();
    assert!(said.starts_with("; fix-up r1 of batch lane-1, ended superseded, folded in (1 red(s) added; 1 a gate measures left"), "{said}");
    let end = "stands on no done ref (carried already)";
    assert!(said.ends_with(end), "{said}");
    let line = of(t.path(), "folded").pop().unwrap();
    assert_eq!(
        (
            &line["units"],
            &line["left"],
            &line["into"],
            &line["parked"]
        ),
        (
            &json!(["review f1 edge"]),
            &json!(["a.txt cover-run"]),
            &json!("r2"),
            &json!([])
        )
    );
    let units = entry_of(&l, "r2")["units"].clone();
    assert_eq!(units, json!(["c.txt cover-run", "review f1 edge"]));
    assert_eq!(fold(&l, "r2", "lane-2"), Ok(String::new()));
}

// Would catch another repair's commit, or a line that is no hand-in, taken for the fix-up's answer.
#[test]
fn a_fix_up_s_answer_is_its_own_last_hand_in_alone() {
    let t = no_repo("lane-fold-answered");
    let line = |event: &str, r: &str, c: &str| {
        format!("{}\n", json!({"event": event, "repair_of": r, "commit": c}))
    };
    let lines = [
        line("done", "r1", "c1"),
        line("done", "r1", "c2"),
        line("done", "r2", "c3"),
        line("moot", "r1", "c4"),
    ];
    std::fs::write(t.path().join(karo_text::names::POOL_LOG), lines.concat()).unwrap();
    assert_eq!(answered(&lane(t.path()), "r1").as_deref(), Some("c2"));
    assert_eq!(answered(&lane(t.path()), "r3"), None);
}
