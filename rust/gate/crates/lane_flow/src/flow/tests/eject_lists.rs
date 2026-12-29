// THE DECISIONS' LISTS AFTER AN EJECTION, in the lane's tree: the ejection is the land crate's (`eject_revert::eject`).

use karo_gate_core::ci::fixtures::{git, put};
use karo_gate_land_carry::eject_revert::{eject, Ejected, Ejection};
use karo_gate_process_checks::checks::process_idents::{refs_stand, regenerate_refs};

use super::{World, STAGING, WORK};

// A hand-in ejected from `staging` leaves its new ledger file, which names a decision: the decision's list on `staging` holds that file.
// Would catch a list taken back with the work, red at the next landing's `check process-idents`.
// Asserts DECISION_FILES_HELD_TO_FORMAT.touched_lists_alone.
#[test]
fn an_ejected_hand_in_s_ledger_file_stays_in_the_list_of_the_decision_it_names() {
    let w = World::new("flow-eject-lists");
    let lane = w.lane();
    git(&lane, &["checkout", "-q", "--detach", STAGING]);
    let commit = |subject: &str| {
        git(&lane, &["add", "-A"]);
        regenerate_refs(&lane, &["FLOW_RULE"]).unwrap();
        git(&lane, &["add", "-A"]);
        git(&lane, &["commit", "-qm", subject]);
        let sha = git(&lane, &["rev-parse", "HEAD"]);
        git(&w.root, &["update-ref", STAGING, &sha]);
        sha
    };
    put(&lane, "docs/process/FLOW_RULE/CLAUDE.md", "the summary\n");
    put(&lane, "docs/process/FLOW_RULE/why.md", "Why.\n");
    commit("900 T02: the decision");
    let ledger = format!("{}/2027-01.md", karo_records::ledger::folder::DIR);
    put(&lane, WORK, "one\n");
    put(&lane, &ledger, "| FLOW_RULE |\n");
    let change = commit("900 T01: the work and its row");
    let e = Ejection {
        branch: STAGING.to_owned(),
        change,
        feature: "900-flow".to_owned(),
        tasks: vec!["T01".to_owned()],
        snapshot: w.tip(STAGING),
        batch: "check-3376".to_owned(),
        why: "red".to_owned(),
        units: vec!["hooks-changed".to_owned()],
        ..Ejection::default()
    };
    eject(&lane, "2026-12-26T11:11:46Z", &e).unwrap();
    git(&lane, &["checkout", "-q", "--detach", STAGING]);
    let list = std::fs::read_to_string(lane.join("docs/process/FLOW_RULE/refs.json")).unwrap();
    assert!(list.contains(&ledger), "{list}");
    assert!(refs_stand(&lane, "FLOW_RULE"));
}

// Two hand-ins of one decision, each with a file that names it and an entry in its history: the first is ejected alone, as check-4441's
// red change was not. Would catch the second taken out for the list or the history both wrote.
// Asserts RED_CHANGE_TAKEN_OFF_STAGING.come_apart_no_stop.
#[test]
fn a_hand_in_is_ejected_alone_where_a_later_one_changed_the_same_decision() {
    let w = World::new("flow-eject-apart");
    let lane = w.lane();
    git(&lane, &["checkout", "-q", "--detach", STAGING]);
    let entry = |n: &str| format!("\n## The {n}\n\n- **Taken**: {n}.\n");
    let commit = |subject: &str, files: &[(&str, &str)]| {
        for (rel, text) in files {
            put(&lane, rel, text);
        }
        git(&lane, &["add", "-A"]);
        regenerate_refs(&lane, &["FLOW_RULE"]).unwrap();
        git(&lane, &["add", "-A"]);
        git(&lane, &["commit", "-qm", subject]);
        let sha = git(&lane, &["rev-parse", "HEAD"]);
        git(&w.root, &["update-ref", STAGING, &sha]);
        sha
    };
    let history = "docs/process/FLOW_RULE/history.md";
    let (zero, one, two) = (entry("decision"), entry("first"), entry("second"));
    let made = [
        ("docs/process/FLOW_RULE/CLAUDE.md", "the summary\n"),
        ("docs/process/FLOW_RULE/why.md", "Why.\n"),
        (history, &*zero),
    ];
    commit("900 T02: the decision", &made);
    let cites = "// PROCESS: FLOW_RULE\n";
    let text = [&*zero, &*one].concat();
    let change = commit(
        "900 T01: the first",
        &[("rust/one.rs", cites), (history, &text)],
    );
    let text = [&*zero, &*one, &*two].concat();
    commit(
        "900 T03: the second",
        &[("rust/two.rs", cites), (history, &text)],
    );
    let e = Ejection {
        branch: STAGING.to_owned(),
        change,
        feature: "900-flow".to_owned(),
        tasks: vec!["T01".to_owned()],
        snapshot: w.tip(STAGING),
        batch: "check-4441".to_owned(),
        why: "red".to_owned(),
        units: vec!["rust/one.rs test".to_owned()],
        ..Ejection::default()
    };
    let got = eject(&lane, "2026-12-28T07:04:27Z", &e).unwrap();
    assert!(
        matches!(&got, Ejected::Reverted { with, .. } if with.is_empty()),
        "{got:?}"
    );
    git(&lane, &["checkout", "-q", "--detach", STAGING]);
    let left = std::fs::read_to_string(lane.join(history)).unwrap();
    assert_eq!(left, [zero, two].concat());
    assert!(!lane.join("rust/one.rs").exists() && lane.join("rust/two.rs").exists());
    assert!(refs_stand(&lane, "FLOW_RULE"));
}
