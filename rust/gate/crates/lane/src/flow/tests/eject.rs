//! CASE 5, THE EJECT OF A PROMOTED TASK (486 T02; spec US3 scenario 5, US1 scenario 4, SC-004): ejecting T01, already on `develop`,
//! reverts in one commit its work, its tick and its archive move - its box open again and no archive part naming it - and the rest of
//! the record stands: T02's line, and T01's plan review record. The ejection is the land crate's (`eject_revert::eject`), on each
//! branch the lane reverts on (`develop`'s line, as a snapshot's candidate holds it, and `staging`'s tip), in the lane's tree.
//! SC-004's "its ledger rows stand" (486 T09, plan D7): the hand-in carries T01's plan review row in its commit, and the revert keeps
//! it as it keeps the rest of the record.

use l7r_gate_core::ci::fixtures::git;
use l7r_gate_land::land::eject_revert::{eject, Ejected, Ejection};

use super::{handed, World, DEVELOP, SPEC, STAGING, WORK};

#[test]
fn ejecting_a_promoted_task_reverts_its_work_its_tick_and_its_archive_move_in_one_commit() {
    let w = World::new("flow-eject");
    w.review_t01();
    handed(&w.hand_in());
    let change = w.tip(STAGING);
    assert!(w.promote());
    assert!(w.ticked_at(DEVELOP, "T01"));
    // the hand-in carried T01's plan review row (486 T09)
    let carried = w.ledger_at(&change);
    assert!(carried.contains("task T01"), "{carried}");
    let lane = w.lane();
    for branch in [DEVELOP, STAGING] {
        let was = w.tip(branch);
        git(&lane, &["checkout", "-q", "--detach", &was]);
        let e = Ejection {
            branch: branch.to_owned(),
            change: change.clone(),
            feature: "900-flow".to_owned(),
            tasks: vec!["T01".to_owned()],
            snapshot: was.clone(),
            batch: "lane-1".to_owned(),
            why: "red".to_owned(),
            units: vec!["notes/flow.txt".to_owned()],
            attempt: String::new(),
            record_red: Vec::new(),
            owners: Vec::new(),
            hold: None,
            repair: None,
        };
        let ejected = eject(&lane, "2026-12-13T00:00:00Z", &e).unwrap();
        assert!(
            matches!(ejected, Ejected::Reverted { .. }),
            "{branch}: {ejected:?}"
        );
        let tip = w.tip(branch);
        // one commit: its parent the tip the ejection found
        assert_eq!(w.tip(&format!("{tip}^")), was, "{branch}");
        let changed = w.changed(&tip);
        assert!(changed.contains(&WORK.to_owned()), "{branch}: {changed:?}");
        // the box open again, no archive part naming it, and the rest of the record standing
        let tasks = w.tasks_at(&tip);
        assert!(tasks.contains("- [ ] T01 "), "{branch}:\n{tasks}");
        assert!(!w.ticked_at(&tip, "T01"), "{branch}:\n{tasks}");
        assert!(tasks.contains("- [ ] T02 "), "{branch}:\n{tasks}");
        let record = git(
            &w.root,
            &["show", &format!("{tip}:{SPEC}/plan-review.json")],
        );
        assert!(record.contains("CLEAR"), "{branch}: {record}");
        // ...and its ledger rows stand (SC-004)
        let rows = w.ledger_at(&tip);
        assert!(rows.contains("task T01"), "{branch}: {rows}");
    }
}
