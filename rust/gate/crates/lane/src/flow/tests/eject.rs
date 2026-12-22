// CASE 5, THE EJECT OF A PROMOTED TASK (486 T02; spec US3 scenario 5, US1 scenario 4, SC-004): ejecting T01, already on `develop`,
// reverts in one commit its work, its tick and its archive move - its box open again and no archive part naming it - and the rest of
// the record stands: T02's line, and T01's plan review record. The ejection is the land crate's (`eject_revert::eject`), on each
// branch the lane reverts on (`develop`'s line, as a snapshot's candidate holds it, and `staging`'s tip), in the lane's tree.
// SC-004's "its ledger rows stand" (486 T09, plan D7): the hand-in carries T01's plan review row in its commit, and the revert keeps
// it as it keeps the rest of the record. CASE 5b (477 T587): a revert reaching past its files reverts nothing, a fix on top filed.
// CASE 5c (477 T644): an eject on `staging` of a change `develop` holds reverts nothing there, a fix on top filed - so no snapshot
// of `staging` reverts what `develop` holds, and the correctness tier is never held red in `reverts-develop`.
// CASE 5d (497 T87): a task's later commits ejected with its hand-in are its one repair's, laid back with it in their order.

use l7r_gate_core::ci::fixtures::git;
use l7r_gate_land_carry::eject_revert::{eject, Ejected, Ejection};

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
    // on develop alone: staging is never reverted of what develop holds (477 T644, CASE 5c)
    {
        let branch = DEVELOP;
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

// CASE 5b (477 T587): an eject whose stacked revert would reach past its change's own files - a later commit on `staging` changing
// T01's file and one of its own, as 477 T580's comment sweep changed 2,905 - reverts nothing: `staging` unmoved, ONE integrate
// repair `why` `on-top` filed for the red fixed on top, its `eject` line ejecting nothing.
#[test]
fn an_eject_whose_revert_reaches_past_its_files_is_fixed_on_top_nothing_reverted() {
    let w = World::new("flow-eject-on-top");
    w.review_t01();
    handed(&w.hand_in());
    let change = w.tip(STAGING);
    let lane = w.lane();
    git(&lane, &["checkout", "-q", "--detach", &change]);
    std::fs::write(lane.join(WORK), "swept\n").unwrap();
    std::fs::create_dir_all(lane.join("notes")).unwrap();
    std::fs::write(lane.join("notes/other.txt"), "swept too\n").unwrap();
    git(&lane, &["add", "-A"]);
    git(&lane, &["commit", "-qm", "477 T580: the sweep"]);
    let swept = git(&lane, &["rev-parse", "HEAD"]);
    git(&lane, &["update-ref", STAGING, &swept]);
    let e = Ejection {
        branch: STAGING.to_owned(),
        change: change.clone(),
        feature: "900-flow".to_owned(),
        tasks: vec!["T01".to_owned()],
        snapshot: swept.clone(),
        batch: "check-1".to_owned(),
        why: "red".to_owned(),
        units: vec!["notes/flow.txt".to_owned()],
        ..Ejection::default()
    };
    let ejected = eject(&lane, "2026-12-15T00:00:00Z", &e).unwrap();
    assert!(matches!(ejected, Ejected::Cannot { .. }), "{ejected:?}");
    assert_eq!(w.tip(STAGING), swept);
    let entries = l7r_lane::lane_log::write::repairs(&w.common);
    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0]["why"], "on-top");
    assert_eq!(entries[0]["units"][0], "notes/flow.txt");
}

// CASE 5c (477 T644, T620's shape): the landing tier's red placed on T01, promoted onto `develop`, with a later commit on `staging`
// after it - lane-554's eject c777b03d6a reverted 477 T620 on `staging` and held the correctness tier red from 16:19Z. Now nothing
// is reverted: `staging` unmoved with T01's work on it, ONE integrate repair `why` `on-top` filed, its `eject` line ejecting nothing.
#[test]
fn an_eject_of_a_change_develop_holds_reverts_nothing_on_staging_and_is_fixed_on_top() {
    let w = World::new("flow-eject-develop-holds");
    w.review_t01();
    handed(&w.hand_in());
    let change = w.tip(STAGING);
    assert!(w.promote());
    let lane = w.lane();
    git(&lane, &["checkout", "-q", "--detach", &w.tip(STAGING)]);
    std::fs::create_dir_all(lane.join("notes")).unwrap();
    std::fs::write(lane.join("notes/later.txt"), "later\n").unwrap();
    git(&lane, &["add", "-A"]);
    git(&lane, &["commit", "-qm", "900 T02: a later hand-in"]);
    let later = git(&lane, &["rev-parse", "HEAD"]);
    git(&lane, &["update-ref", STAGING, &later]);
    let e = Ejection {
        branch: STAGING.to_owned(),
        change: change.clone(),
        feature: "900-flow".to_owned(),
        tasks: vec!["T01".to_owned()],
        snapshot: w.tip(DEVELOP),
        batch: "lane-1".to_owned(),
        why: "red".to_owned(),
        units: vec!["notes/flow.txt".to_owned()],
        ..Ejection::default()
    };
    let ejected = eject(&lane, "2026-12-16T15:37:35Z", &e).unwrap();
    assert!(matches!(ejected, Ejected::Cannot { .. }), "{ejected:?}");
    assert_eq!(w.tip(STAGING), later);
    let work = git(&w.root, &["show", &format!("{later}:{WORK}")]);
    let held = git(&w.root, &["show", &format!("{change}:{WORK}")]);
    assert_eq!(work, held);
    assert!(w.ticked_at(STAGING, "T01"));
    let entries = l7r_lane::lane_log::write::repairs(&w.common);
    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0]["why"], "on-top");
    assert_eq!(entries[0]["kind"], "integrate");
    let attempt = entries[0]["attempt"].as_str().unwrap_or_default();
    assert!(attempt.contains("develop holds the change"), "{attempt}");
}

// CASE 5d, check-3375's eject of 495 T77 (2026-12-20T11:11Z): its hand-in and its close-out's three format rounds reverted as one,
// but its repair r663 held the hand-in alone, and r664 to r666 each a round. One repair now names all four, and its handout's
// applies, each stacked in the order named, stand at the tree the eject took out.
#[test]
fn a_task_s_later_commits_ejected_with_its_hand_in_are_laid_back_by_its_one_repair() {
    use l7r_gate_core::ci::fixtures::put;
    use l7r_gate_land_carry::carry::apply::{apply, Applied};

    let w = World::new("flow-eject-rounds");
    let lane = w.lane();
    git(&lane, &["checkout", "-q", "--detach", STAGING]);
    let commit = |subject: &str, file: &str, text: &str| {
        put(&lane, file, text);
        git(&lane, &["add", "-A"]);
        git(&lane, &["commit", "-qm", subject]);
        let sha = git(&lane, &["rev-parse", "HEAD"]);
        git(&w.root, &["update-ref", STAGING, &sha]);
        sha
    };
    let mut changes = vec![commit("900 T01: converted", WORK, "one\ntwo\nthree\n")];
    // another task's commit between, on a file of its own: it stays
    commit("900 T02: other", "notes/other.txt", "other\n");
    changes.push(commit("900 T01: round 1", WORK, "One\ntwo\nthree\n"));
    changes.push(commit("900 T01: round 1 facts", WORK, "One\nTwo\nthree\n"));
    changes.push(commit("900 T01: round 2", WORK, "One\nTwo\nThree\n"));
    let whole = w.tip(&format!("{STAGING}^{{tree}}"));
    let e = Ejection {
        branch: STAGING.to_owned(),
        change: changes[0].clone(),
        feature: "900-flow".to_owned(),
        tasks: vec!["T01".to_owned()],
        snapshot: w.tip(STAGING),
        batch: "check-3375".to_owned(),
        why: "red".to_owned(),
        units: vec!["hooks-changed".to_owned()],
        ..Ejection::default()
    };
    eject(&lane, "2026-12-20T11:11:46Z", &e).unwrap();
    let tree = w.tip(&format!("{STAGING}^{{tree}}"));
    assert_ne!(tree, whole);
    // one open repair, the task's own, naming every commit in its order
    let open = l7r_queue::builder_queue::repairs::open(&w.common);
    assert_eq!(open.len(), 1, "{open:?}");
    assert_eq!(open[0].tasks, ["T01"]);
    assert_eq!(open[0].changes, changes);
    // the handout's applies of them (`keep=pick:`), on staging's tip
    git(&lane, &["checkout", "-q", "--detach", STAGING]);
    for (i, sha) in open[0].changes.iter().enumerate() {
        let got = apply(&lane, sha, i > 0).unwrap();
        assert!(matches!(got, Applied::Verified { .. }), "{sha}: {got:?}");
    }
    assert_eq!(git(&lane, &["write-tree"]), whole);
}
