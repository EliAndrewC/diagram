// CASE 2, THE PROMOTION (486 T01; spec US3 scenario 2, SC-002): the correctness tier's promotion moves `develop` to the hand-in, and
// no commit of its own changes a tracked file - a merge it makes adds no change of its own - so the box is ticked on `develop`
// because the hand-in's commit is there. Red on e935ac6d06's code: the promotion ticks the box on `develop` in a commit of its own
// (`lane_tier/src/snapshot/promoted.rs`, 477 T198), the second writer of the task's state.

use std::path::Path;

use l7r_gate_core::ci::fixtures::git;

use super::{handed, World, DEVELOP, SPEC, STAGING};

#[test]
fn the_promotion_adds_no_change_of_its_own_and_develop_holds_the_hand_in_s_tick() {
    let w = World::new("flow-promotion");
    handed(&w.hand_in());
    let hand_in = w.tip(STAGING);
    assert!(w.promote());
    let develop = w.tip(DEVELOP);
    // develop holds the hand-in
    git(
        &w.root,
        &["merge-base", "--is-ancestor", &hand_in, &develop],
    );
    // and no commit of the promotion's own changes a tracked file: develop's tree is the hand-in's
    let own = git(&w.root, &["diff", "--name-only", &hand_in, &develop]);
    assert_eq!(own, "", "the promotion's own change on develop");
    // the box ticked on develop, by the hand-in's own commit
    assert!(w.ticked_at(&develop, "T01"), "{}", w.tasks_at(&develop));
    assert!(w.ticked_at(&hand_in, "T01"), "{}", w.tasks_at(&hand_in));
}

// CASE: QUEUED FOR ONE STAGE AT A TIME (494 T47): `make lane` reads the hand-in as promotion's until the promotion moves `develop` to
// it, and as validation's from then on.
#[test]
fn make_lane_says_the_hand_in_waits_for_promotion_and_once_promoted_for_validation() {
    let w = World::new("flow-promotion-queued");
    let waits = || crate::lane::tests::ask(&["status"], &w.root).stdout;
    handed(&w.hand_in());
    let said = waits();
    assert!(said.contains(", 1 waiting (1 for promotion)\n"), "{said}");
    assert!(w.promote());
    let said = waits();
    assert!(said.contains(", 1 waiting (1 for validation)\n"), "{said}");
}

// CASE: A FILING PUT ONTO `develop` WHILE THE SNAPSHOT RAN, `staging` MOVED ON SINCE (489 T99; check-3178, 2026-12-18): the hand-in
// archives T01, the filing adds T03 where T01's box stood, `staging` takes both and then T04, which waits there. The promotion's
// merge of the hand-in and the filing met `staging` over two merge bases and the green was thrown away.
#[test]
fn a_green_hand_in_is_promoted_over_a_filing_develop_took_while_it_ran_with_staging_further_on() {
    let w = World::new("flow-promotion-filings");
    let by = l7r_lane::tiers::By {
        why: "the flow test files onto develop at once",
        who: "t",
        utc: "2026-12-18T00:00:00Z",
    };
    let clone = l7r_lane::tiers::clone_of(&w.common);
    l7r_lane::tiers::set(&clone, l7r_lane::tiers::START_BASE, "develop", by).unwrap();
    handed(&w.hand_in());
    let hand_in = w.tip(STAGING);
    let file = |id: &str| {
        let boxed = format!("- [ ] {id} filed\n      research: rendering\n- [ ] T02");
        w.file_tasks(&|text| text.replacen("- [ ] T02", &boxed, 1));
    };
    assert!(w.promote_during(&|| {
        let tip = w.tip(STAGING);
        file("T03");
        let to = w.tip(STAGING);
        let track = l7r_gate_land_filing::fast_track::filed(&w.root, &tip, &to).unwrap();
        assert!(
            track.said().contains("put onto develop at once"),
            "{track:?}"
        );
        file("T04");
    }));
    let develop = w.tip(DEVELOP);
    git(
        &w.root,
        &["merge-base", "--is-ancestor", &hand_in, &develop],
    );
    assert!(w.ticked_at(&develop, "T01"), "{}", w.tasks_at(&develop));
    let path = format!("{SPEC}/tasks.md");
    let count = |rev: &str, id: &str| {
        let text = git(&w.root, &["show", &format!("{rev}:{path}")]);
        text.matches(&format!("{id} filed")).count()
    };
    let held = |rev: &str| [count(rev, "T03"), count(rev, "T04")];
    assert_eq!([held(&develop), held(STAGING)], [[1, 0], [1, 1]]);
}

// CASE: A TASK FILED WITH ITS QUEUE LINE WHILE THE SNAPSHOT RAN (497 T45; the GM, 2026-12-19: "new tasks straight onto develop"):
// `staging` holds a queue `develop` lacks, so the filing conflicts there (497 T42's queue line, 2026-12-19). The task and its line are
// on `develop` at once, and the promotion of the hand-in takes them, each thing once.
#[test]
fn a_task_filed_with_its_queue_line_is_on_develop_at_once_and_the_promotion_takes_both() {
    let w = World::new("flow-promotion-additions");
    let by = l7r_lane::tiers::By {
        why: "the flow test files onto develop at once",
        who: "t",
        utc: "2026-12-20T00:00:00Z",
    };
    let clone = l7r_lane::tiers::clone_of(&w.common);
    l7r_lane::tiers::set(&clone, l7r_lane::tiers::START_BASE, "develop", by).unwrap();
    handed(&w.hand_in());
    let path = format!("{SPEC}/queue.txt");
    let queued = |lines: &str| {
        git(&w.tree, &["checkout", "-q", "--detach", STAGING]);
        l7r_gate_core::ci::fixtures::put(&w.tree, &path, lines);
        git(&w.tree, &["add", &path]);
        git(&w.tree, &["commit", "-qm", "900: a queue line"]);
        let to = git(&w.tree, &["rev-parse", "HEAD"]);
        git(&w.root, &["update-ref", STAGING, &to]);
    };
    queued("# the queue\nT02 fix\n");
    let queue = || git(&w.root, &["show", &format!("{DEVELOP}:{path}")]);
    assert!(w.promote_during(&|| {
        let tip = w.tip(STAGING);
        w.file_tasks(&|text| format!("{text}- [ ] T03 filed\n      research: rendering\n"));
        queued("# the queue\nT02 fix\nT03 fix\n");
        let to = w.tip(STAGING);
        let track = l7r_gate_land_filing::fast_track::filed(&w.root, &tip, &to).unwrap();
        assert!(
            track.said().contains("put onto develop at once"),
            "{track:?}"
        );
        // on develop while the hand-in is still under check
        assert_eq!(queue(), "# the queue\nT03 fix");
        assert!(!w.ticked_at(DEVELOP, "T01"));
        assert!(w.tasks_at(DEVELOP).contains("T03 filed"));
    }));
    assert_eq!(queue(), "# the queue\nT02 fix\nT03 fix");
    let tasks = w.tasks_at(DEVELOP);
    assert_eq!(tasks.matches("T03 filed").count(), 1, "{tasks}");
    assert!(w.ticked_at(DEVELOP, "T01"), "{tasks}");
}

// CASE: DOCUMENTS BUILT ON AN EJECTED CHANGE (494 T52; from 02:07Z 2026-12-19): T01 is ejected and its repair not yet in; a hand-in of
// documents alone, its tree's base holding T01 and not the revert, is promoted at the next step and holds nothing after it.
#[test]
fn a_hand_in_of_documents_built_on_an_ejected_change_is_promoted_before_the_repair() {
    let w = World::new("flow-promotion-documents");
    let before = w.tip(DEVELOP);
    super::repair::ejected(&w);
    let told = built_on_the_ejected(&w, "docs/flow.md");
    assert!(w.promote(), "the snapshot runs");
    assert_ne!(w.tip(DEVELOP), before);
    git(&w.root, &["merge-base", "--is-ancestor", &told, DEVELOP]);
}

// CASE: CODE BUILT ON AN EJECTED CHANGE (494 T58): the hand-in waits for the repair and holds `develop`, so the builder that holds the
// repair is on the critical path - its tree's builds take the critical slot - and a builder that holds another task is not.
#[test]
fn the_builder_of_a_repair_that_holds_promotion_is_on_the_critical_path() {
    use l7r_lane::lane_log::promotion::awaited;
    let w = World::new("flow-promotion-awaited");
    let before = w.tip(DEVELOP);
    let repair = super::repair::ejected(&w);
    super::repair::held_as(&w, (super::FEATURE, "T01"), Some(&repair));
    assert_eq!(
        awaited(&w.common, &w.tree),
        None,
        "nothing waits for it yet"
    );
    built_on_the_ejected(&w, "notes/more.txt");
    w.promote();
    assert_eq!(w.tip(DEVELOP), before, "promotion waits");
    assert_eq!(awaited(&w.common, &w.tree), Some(repair));
    super::repair::held_as(&w, (super::FEATURE, "T02"), None);
    assert_eq!(awaited(&w.common, &w.tree), None);
}

// CASE: A RED CHANGE WHOSE REVERT CANNOT BE MADE (497 T61; check-3359, 2026-12-20): T01 is red, a sweep over its file keeps its revert from
// being made, and its repair is filed on top. `develop` stands, nothing run and no other change ejected, until that repair is in; then
// the whole of `staging` is promoted.
#[test]
fn promotion_waits_for_the_repair_of_a_red_change_it_could_not_revert() {
    use l7r_lane::lane_log::write;
    let w = World::new("flow-promotion-on-top");
    w.review_t01();
    handed(&w.hand_in());
    let before = w.tip(DEVELOP);
    let lane = w.lane();
    let put = |files: &[&str], subject: &str| {
        git(&lane, &["checkout", "-q", "--detach", STAGING]);
        for f in files {
            l7r_gate_core::ci::fixtures::put(&lane, f, &format!("{subject}\n"));
        }
        git(&lane, &["add", "-A"]);
        git(&lane, &["commit", "-qm", subject]);
        let sha = git(&lane, &["rev-parse", "HEAD"]);
        git(&lane, &["update-ref", STAGING, &sha]);
        sha
    };
    put(&[super::WORK, "notes/other.txt"], "477 T580: the sweep");
    let red = |tree: &Path, _: &str| {
        i32::from(tree.join(super::WORK).exists() && !tree.join("notes/fix.txt").exists())
    };
    assert!(w.promote_by(&red));
    let entries = write::repairs(&w.common);
    assert_eq!(entries.len(), 1, "{entries:?}");
    assert_eq!(entries[0]["why"], "on-top");
    put(&["notes/later.txt"], "900 T02: a later hand-in");
    assert!(!w.promote_by(&red), "nothing is run before the repair");
    assert_eq!(w.tip(DEVELOP), before);
    let said = crate::lane::tests::ask(&["status"], &w.root).stdout;
    assert!(
        said.contains("is red and could not be reverted; it waits for repair"),
        "{said}"
    );
    let fix = put(&["notes/fix.txt"], "900 T01 repair: the red mended on top");
    let done = serde_json::json!({"utc": "2026-12-20T06:17:42Z", "event": "done", "tree": "t", "detail": "900 T01", "commit": fix,
        "repair_of": entries[0]["repair"], "base": "staged"});
    let log = w.common.join(l7r_base::names::POOL_LOG);
    let text = std::fs::read_to_string(&log).unwrap_or_default();
    std::fs::write(&log, format!("{text}{done}\n")).unwrap();
    assert!(w.promote_by(&red));
    git(&w.root, &["merge-base", "--is-ancestor", &fix, DEVELOP]);
    assert_eq!(write::repairs(&w.common).len(), 1, "nothing else ejected");
}

// A hand-in of `file` on `staging`, T02's, its tree's base holding the ejected T01 and not the revert.
fn built_on_the_ejected(w: &World, file: &str) -> String {
    let change = git(&w.root, &["rev-parse", &format!("{STAGING}^")]);
    git(&w.tree, &["checkout", "-q", "--detach", STAGING]);
    l7r_gate_core::ci::fixtures::put(&w.tree, file, "the flow, told\n");
    git(&w.tree, &["add", file]);
    git(&w.tree, &["commit", "-qm", "900 T02: the flow told"]);
    let told = git(&w.tree, &["rev-parse", "HEAD"]);
    git(&w.root, &["update-ref", STAGING, &told]);
    let done = serde_json::json!({"utc": "2026-12-19T02:06:00Z", "event": "done", "tree": "t", "detail": "900 T02", "commit": told,
        "handed_in": true, "base": "staged", "built_on": [change]});
    let log = w.common.join(l7r_base::names::POOL_LOG);
    let text = std::fs::read_to_string(&log).unwrap_or_default();
    std::fs::write(&log, format!("{text}{done}\n")).unwrap();
    told
}

// CASE: MAIN IN CONFLICT WITH `staging` (497 T31): the tier files the taking's repair and goes on promoting, so its builder is on the
// critical path only once the lane declines to form a batch for that main.
#[test]
fn the_builder_of_main_s_conflict_is_on_the_critical_path_once_validation_stands_for_it() {
    use l7r_lane::lane_log::{promotion::awaited, write};
    let w = World::new("flow-promotion-main-conflict");
    let lane = w.lane();
    let edit = |text: &str| {
        std::fs::write(lane.join("a.txt"), text).unwrap();
        git(&lane, &["commit", "-qam", text]);
    };
    edit("main's own");
    git(&lane, &["push", "-q", "origin", "HEAD:refs/heads/main"]);
    git(&w.root, &["fetch", "-q", "origin"]);
    git(&lane, &["checkout", "-q", "--detach", STAGING]);
    edit("staging's own");
    git(&lane, &["update-ref", STAGING, "HEAD"]);
    assert!(w.promote(), "promotion goes on without main");
    let entries = write::repairs(&w.common);
    let repair = entries[0]["repair"].as_str().unwrap().to_owned();
    super::repair::held_as(&w, ("main", &repair), Some(&repair));
    assert_eq!(awaited(&w.common, &w.tree), None, "nothing waits for it");
    let main = w.tip("origin/main");
    let why = format!("a taking of origin/main {} is in flight", &main[..10]);
    let line = serde_json::json!({"why": why, "at": 1.0});
    write::append(&w.common, "2026-12-20T01:43:06Z", "declines", &line).unwrap();
    assert_eq!(awaited(&w.common, &w.tree), Some(repair));
}

// CASE: A RED MENDED ON `staging` WHILE IT IS BISECTED (497 T78; check-3370 and 497 T74, 2026-12-20): T01's repair of the red, its
// subject naming the snapshot, is handed in during the first prefix; the search ends there, nothing ejected, and the next snapshot
// holds both and moves `develop`.
#[test]
fn a_red_mended_by_a_hand_in_during_its_bisection_ejects_nothing_and_the_next_snapshot_is_green() {
    let w = World::new("flow-promotion-mended");
    handed(&w.hand_in());
    let lane = w.lane();
    let put = |file: &str, subject: &str| {
        git(&lane, &["checkout", "-q", "--detach", STAGING]);
        l7r_gate_core::ci::fixtures::put(&lane, file, "later\n");
        git(&lane, &["add", "-A"]);
        git(&lane, &["commit", "-qm", subject]);
        git(&lane, &["update-ref", STAGING, "HEAD"]);
        git(&lane, &["rev-parse", "HEAD"])
    };
    put("notes/two.txt", "900: a second change");
    put("notes/three.txt", "900: a third change");
    let runs = std::cell::Cell::new(0);
    let red = |tree: &Path, _: &str| {
        runs.set(runs.get() + 1);
        if runs.get() == 2 {
            let fix = put("notes/fix.txt", "900 T02: check-1's red mended");
            let done = serde_json::json!({"utc": "2026-12-20T09:42:53Z", "event": "done", "tree": "t", "detail": "900 T02",
                "commit": fix, "handed_in": true, "base": "staged"});
            let log = w.common.join(l7r_base::names::POOL_LOG);
            let text = std::fs::read_to_string(&log).unwrap_or_default();
            std::fs::write(&log, format!("{text}{done}\n")).unwrap();
        }
        i32::from(tree.join(super::WORK).exists() && !tree.join("notes/fix.txt").exists())
    };
    assert!(w.promote_by(&red));
    assert_eq!(runs.get(), 2, "the snapshot and one prefix");
    assert!(w.ticked_at(STAGING, "T01"), "T01 not ejected");
    assert!(w.promote_by(&red));
    assert_eq!(w.tip(DEVELOP), w.tip(STAGING));
    assert!(l7r_lane::lane_log::write::repairs(&w.common).is_empty());
}

// CASE: A HAND-IN WHOSE OWN RED A LATER CHANGE CURES (501 T59; check-3488 and 51ae244124, 2026-12-21): T01's work fails one test until
// a later change mends it, and the change between them fails another, the snapshot's. The bisection goes past T01, the other change
// is ejected, and T01 is promoted.
#[test]
fn a_hand_in_red_alone_in_a_test_the_batch_cures_is_not_blamed_for_the_snapshot_s_red() {
    let w = World::new("flow-promotion-cured");
    handed(&w.hand_in());
    let lane = w.lane();
    for (file, subject) in [
        ("notes/bad.txt", "900: a change red for good"),
        ("notes/cure.txt", "900: T01's own red mended"),
    ] {
        git(&lane, &["checkout", "-q", "--detach", STAGING]);
        l7r_gate_core::ci::fixtures::put(&lane, file, "later\n");
        git(&lane, &["add", "-A"]);
        git(&lane, &["commit", "-qm", subject]);
        git(&lane, &["update-ref", STAGING, "HEAD"]);
    }
    let red = |tree: &Path, _: &str| {
        let has = |f: &str| tree.join(f).exists();
        let mut said = String::new();
        if has(super::WORK) && !has("notes/cure.txt") {
            said.push_str("thread 'cured' panicked at gate/x/src/cured.rs:1:1:\n");
        }
        if has("notes/bad.txt") {
            said.push_str("thread 'bad' panicked at gate/x/src/bad.rs:1:1:\n");
        }
        (i32::from(!said.is_empty()), said)
    };
    assert!(w.promote_saying(&red));
    w.promote_saying(&red);
    let log = crate::log::read(&w.common).to_vec();
    assert!(w.ticked_at(STAGING, "T01"), "T01 not ejected: {log:#?}");
    assert_eq!(w.tip(DEVELOP), w.tip(STAGING), "{log:#?}");
    let held = git(&w.root, &["ls-tree", "-r", "--name-only", DEVELOP]);
    assert!(held.lines().any(|f| f == super::WORK), "{held}");
    assert!(!held.lines().any(|f| f == "notes/bad.txt"), "{held}");
}

// CASE: A PLAN STUB REPEATED ON `develop` AND `staging` (502 T56; check-3588, 2026-12-22): crossed filings left one stub three times,
// the same bytes, on both. A section filed onto `develop` while the next snapshot runs meets the snapshot's own beside it, and the
// green is promoted, the stub there once.
#[test]
fn a_green_is_promoted_over_a_plan_stub_repeated_on_both_sides() {
    let w = World::new("flow-promotion-repeated-stub");
    let by = l7r_lane::tiers::By {
        why: "the flow test files onto develop at once",
        who: "t",
        utc: "2026-12-22T00:00:00Z",
    };
    let clone = l7r_lane::tiers::clone_of(&w.common);
    l7r_lane::tiers::set(&clone, l7r_lane::tiers::START_BASE, "develop", by).unwrap();
    handed(&w.hand_in());
    let path = format!("{SPEC}/plan.md");
    let stub = "\n### T02 (<why>)\n\n- fill me\n";
    let planned = |more: &str| {
        git(&w.tree, &["checkout", "-q", "--detach", STAGING]);
        let text = format!("{}{}{more}", super::PLAN, stub.repeat(3));
        l7r_gate_core::ci::fixtures::put(&w.tree, &path, &text);
        git(&w.tree, &["add", &path]);
        git(&w.tree, &["commit", "-qm", "900: a plan section"]);
        let to = git(&w.tree, &["rev-parse", "HEAD"]);
        git(&w.root, &["update-ref", STAGING, &to]);
    };
    planned("");
    assert!(w.promote());
    assert_eq!(w.tip(DEVELOP), w.tip(STAGING), "the repeats on both");
    let three = "\n### T03 (three)\n\n- the snapshot's\n";
    planned(three);
    let snapshot = w.tip(STAGING);
    assert!(w.promote_during(&|| {
        planned(&format!("{three}\n### T04 (four)\n\n- filed\n"));
        let to = w.tip(STAGING);
        let track = l7r_gate_land_filing::fast_track::filed(&w.root, &snapshot, &to).unwrap();
        assert!(
            track.said().contains("put onto develop at once"),
            "{track:?}"
        );
    }));
    let develop = w.tip(DEVELOP);
    git(
        &w.root,
        &["merge-base", "--is-ancestor", &snapshot, &develop],
    );
    let plan = git(&w.root, &["show", &format!("{develop}:{path}")]);
    let held = |head: &str| plan.matches(head).count();
    assert_eq!(
        ["### T02 (", "### T03 (", "### T04 ("].map(held),
        [1, 1, 1],
        "{plan}"
    );
}
