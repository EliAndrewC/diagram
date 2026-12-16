// The review tier at the push and at `make decide` (461 T173): past the builder's, no plan review is owed at the push and no
// section of a task at `make decide`; at `builder` both as before.

use super::{feature_at, git, repo, repo_at, run, PLAN, TASKS};

// Asserts PLAN_REVIEWED_BEFORE_TICK.builder_tier.
#[test]
fn past_the_builder_s_review_tier_the_push_owes_no_plan_review_and_decide_no_section() {
    {
        let tier = "develop-to-main";
        let root = repo_at(tier);
        std::fs::write(root.join("README"), "x").unwrap();
        git(&root, &["add", "-A"]);
        git(&root, &["commit", "-qm", "base"]);
        git(&root, &["update-ref", "refs/remotes/origin/main", "HEAD"]);
        // a ticked task and a plan with no section of it, and no review: the builder's tier owes it, this one does not
        let dir = feature_at(&root, Some(PLAN), None, "001-a");
        std::fs::write(
            dir.join("tasks.md"),
            TASKS.replace("- [ ] T01", "- [x] T01"),
        )
        .unwrap();
        git(&root, &["add", "-A"]);
        git(&root, &["commit", "-qm", "work"]);
        let owed = run(&root, &["push"]);
        assert_eq!((owed.code, owed.stdout.as_str()), (0, ""));
        let decided = run(&root, &["decide", "001", "T77"]);
        assert_eq!(decided.code, 0, "{}", decided.stderr);
        assert!(decided.stdout.starts_with(&format!("decide: review-tier is {tier} - T77 owes no plan section and no make decide; commit with a Decisions: list")));
        // a section-sha still asks for its section
        assert_eq!(run(&root, &["section-sha", "001", "T77"]).code, 2);
    }
    // the builder's tier refuses the same push and the same decide
    let root = repo();
    std::fs::write(root.join("README"), "x").unwrap();
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "base"]);
    git(&root, &["update-ref", "refs/remotes/origin/main", "HEAD"]);
    let dir = feature_at(&root, Some(PLAN), None, "001-a");
    std::fs::write(
        dir.join("tasks.md"),
        TASKS.replace("- [ ] T01", "- [x] T01"),
    )
    .unwrap();
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "work"]);
    assert_eq!(run(&root, &["push"]).code, 1);
    assert_eq!(run(&root, &["decide", "001", "T77"]).code, 2);
}

// 464 T09: at the push the lane makes for a snapshot batch, its tier review owed or red is a row; green, an `origin` batch, no
// batch named, the builder's tier or the hand-in base not `staged` owe nothing.
// Asserts PLAN_REVIEWED_BEFORE_TICK.builder_tier.
#[test]
fn a_snapshot_batch_s_push_owes_its_tier_review_until_it_is_green() {
    use l7r_gate_reviews::reviews::tier_review::{self, Change};
    use l7r_shared::tiers::ReviewTier;
    let root = repo_at("develop-to-main");
    let common = root.join(".git");
    let record = |base: &str| {
        let r = serde_json::json!({"review-tier": {"state": "develop-to-main"}, "hand-in-base": {"state": base}});
        std::fs::write(root.join(l7r_shared::switches::FILE), r.to_string()).unwrap();
    };
    record("staged");
    let line = |fields: serde_json::Value| {
        l7r_shared::lane_log::write::append(&common, "u", "batch", &fields).unwrap();
    };
    line(serde_json::json!({"batch": "lane-1", "mode": "snapshot", "changes": ["abc1234567"]}));
    line(serde_json::json!({"batch": "lane-2", "changes": ["def1234567"]}));
    let owed = |batch: Option<&str>| {
        super::super::tier_review_owed_for(&root, ReviewTier::DevelopToMain, batch)
    };
    let rows = owed(Some("lane-1"));
    assert_eq!(rows.len(), 1);
    assert_eq!(
        (rows[0].0.as_str(), rows[0].1),
        ("lane batch lane-1", "tier-review-owed")
    );
    assert!(
        rows[0]
            .2
            .contains("make tier-review DO=bundle BATCH=lane-1"),
        "{}",
        rows[0].2
    );
    // an origin batch, no batch, another tier, another base: nothing
    assert!(owed(Some("lane-2")).is_empty());
    assert!(owed(None).is_empty());
    assert!(
        super::super::tier_review_owed_for(&root, ReviewTier::Builder, Some("lane-1")).is_empty()
    );
    record("origin");
    assert!(owed(Some("lane-1")).is_empty());
    record("staged");
    // red on a finding, then green once fixed
    let changes = [Change {
        commit: "abc1234567".to_owned(),
        feature: "464".to_owned(),
        tasks: vec!["T01".to_owned()],
    }];
    let reply =
        "FINDING abc1234 | scope | dependent: no | occurred: yes | too much\nVERDICT: FINDINGS\n";
    tier_review::record(&common, "u", "lane-1", &changes, reply).unwrap();
    let rows = owed(Some("lane-1"));
    assert_eq!(rows[0].1, "tier-review-red");
    assert!(rows[0].2.contains("review f1 scope"), "{}", rows[0].2);
    tier_review::fixed(
        &common,
        "u",
        "lane-1",
        "fff",
        "ANSWERED f1 | x\nVERDICT: CLEAR\nSTOPS: no\n",
    )
    .unwrap();
    assert!(owed(Some("lane-1")).is_empty());
}

// 464 T138 (batch lane-41 on 2026-11-30, attempt log `lane-41-2.log`): the lane ejected the change the review's one finding was on
// (f71 on 464 T129, repair r77), and the rest ran again - but the push's plan gate still read the batch's review red and refused
// `lane batch lane-41 (tier-review-red)`, so the runner stopped. A finding on a change the batch ejected is answered by the
// ejection: with every finding so answered the push owes nothing; a finding on a change still in the batch is still a row.
// Asserts PLAN_REVIEWED_BEFORE_TICK.builder_tier.
#[test]
fn a_finding_on_a_change_the_batch_ejected_is_answered_and_the_push_owes_nothing() {
    use l7r_gate_reviews::reviews::tier_review::{self, Change};
    use l7r_shared::tiers::ReviewTier;
    let root = repo_at("develop-to-main");
    let common = root.join(".git");
    let r = serde_json::json!({"review-tier": {"state": "develop-to-main"}, "hand-in-base": {"state": "staged"}});
    std::fs::write(root.join(l7r_shared::switches::FILE), r.to_string()).unwrap();
    let line = |event: &str, fields: serde_json::Value| {
        l7r_shared::lane_log::write::append(&common, "u", event, &fields).unwrap();
    };
    let (kept, faulted) = (
        "9417e4b5b8e93377f97ecd6ee08debddf4bc54af",
        "c6aeed6c5481ae6d6a1d12370db8a0dab51ce7c9",
    );
    line(
        "batch",
        serde_json::json!({"batch": "lane-41", "mode": "snapshot", "changes": [kept, faulted]}),
    );
    let change = |commit: &str, task: &str| Change {
        commit: commit.to_owned(),
        feature: "464".to_owned(),
        tasks: vec![task.to_owned()],
    };
    let changes = [change(kept, "T132"), change(faulted, "T129")];
    let reply = format!("FINDING {} | edge | dependent: no | occurred: no | the spanning repair\nVERDICT: FINDINGS\n", &faulted[..10]);
    tier_review::record(&common, "u", "lane-41", &changes, &reply).unwrap();
    let owed =
        || super::super::tier_review_owed_for(&root, ReviewTier::DevelopToMain, Some("lane-41"));
    assert_eq!(owed()[0].1, "tier-review-red");
    // another batch's ejection of the change answers nothing here
    line(
        "eject",
        serde_json::json!({"batch": "lane-40", "change": faulted, "repair": "r1", "why": "red"}),
    );
    assert_eq!(owed()[0].1, "tier-review-red");
    // the batch's own ejection of it, as lane-41's attempt 1 wrote it: answered, the push owes nothing
    line(
        "eject",
        serde_json::json!({"batch": "lane-41", "change": faulted, "repair": "r77", "why": "red"}),
    );
    assert!(owed().is_empty(), "{:?}", owed());
    assert_eq!(
        tier_review::standing(&common, "lane-41"),
        tier_review::State::Green
    );
    // a second finding, on the change still in the batch, is still red - and names only itself
    let more = format!(
        "FINDING {} | scope | dependent: no | occurred: no | the box\nVERDICT: FINDINGS\n",
        &kept[..10]
    );
    tier_review::record(&common, "u", "lane-41", &changes, &more).unwrap();
    let rows = owed();
    assert_eq!(rows[0].1, "tier-review-red");
    assert!(rows[0].2.contains("(review f2 scope)"), "{}", rows[0].2);
}

// 483 T55: at `staged-to-develop` a snapshot batch's push owes the review of the correctness tier's snapshot that moved `develop` to
// its tip - a row while that review is owed or red, none once green, and none for a tip no reviewed move names.
// Asserts PLAN_REVIEWED_BEFORE_TICK.builder_tier.
#[test]
fn at_staged_to_develop_the_push_owes_the_review_of_the_snapshot_that_moved_develop() {
    use l7r_gate_reviews::reviews::tier_review::{self, Change};
    use l7r_shared::tiers::ReviewTier;
    let root = repo_at("staged-to-develop");
    let common = root.join(".git");
    let r = serde_json::json!({"review-tier": {"state": "staged-to-develop"}, "hand-in-base": {"state": "staged"}});
    std::fs::write(root.join(l7r_shared::switches::FILE), r.to_string()).unwrap();
    let line = |event: &str, fields: serde_json::Value| {
        l7r_shared::lane_log::write::append(&common, "u", event, &fields).unwrap();
    };
    line(
        "batch",
        serde_json::json!({"batch": "lane-1", "mode": "snapshot", "snapshot": "d1", "changes": ["abc1234567"]}),
    );
    line(
        "batch",
        serde_json::json!({"batch": "lane-2", "mode": "snapshot", "snapshot": "d2", "changes": ["def1234567"]}),
    );
    line(
        "moved",
        serde_json::json!({"tier": "check", "id": "check-1", "snapshot": "s1", "to": "d1", "review": "check-1"}),
    );
    line(
        "moved",
        serde_json::json!({"tier": "check", "id": "check-2", "snapshot": "d2"}),
    );
    let owed = |batch: &str| {
        super::super::tier_review_owed_for(&root, ReviewTier::StagedToDevelop, Some(batch))
    };
    let rows = owed("lane-1");
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].1, "tier-review-owed");
    assert!(rows[0].2.contains("BATCH=check-1"), "{}", rows[0].2);
    // a move that asked no review owes nothing
    assert!(owed("lane-2").is_empty());
    let changes = [Change {
        commit: "abc1234567".to_owned(),
        feature: "483".to_owned(),
        tasks: vec!["T55".to_owned()],
    }];
    let reply = "FINDING abc1234 | redo | dependent: no | occurred: yes | x\nVERDICT: FINDINGS\n";
    tier_review::record(&common, "u", "check-1", &changes, reply).unwrap();
    let rows = owed("lane-1");
    assert_eq!(rows[0].1, "tier-review-red");
    assert!(rows[0].2.contains("review f1 redo"), "{}", rows[0].2);
    // the tier ejected the change the finding named: answered, the push owes nothing
    line(
        "eject",
        serde_json::json!({"batch": "check-1", "change": "abc1234567"}),
    );
    assert!(owed("lane-1").is_empty(), "{:?}", owed("lane-1"));
}

// 485 T78 (485 T57's close-out, process-drift DRIFTED on plan.rs's door): a push's honored `PLAN_REVIEW_OK` is recorded with what
// the push held at its review tier - past the builder's the tier review's rows, never `push_held`'s plan-review rows the push
// never applied; at the builder's, `push_held`'s rows as before.
// Asserts PLAN_REVIEWED_BEFORE_TICK.builder_tier.
#[test]
fn a_push_s_bypass_record_holds_what_the_push_held_at_its_review_tier() {
    use l7r_shared::tiers::ReviewTier;
    let root = repo_at("develop-to-main");
    let common = root.join(".git");
    let r = serde_json::json!({"review-tier": {"state": "develop-to-main"}, "hand-in-base": {"state": "staged"}});
    std::fs::write(root.join(l7r_shared::switches::FILE), r.to_string()).unwrap();
    std::fs::write(root.join("README"), "x").unwrap();
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "base"]);
    let base = git(&root, &["rev-parse", "HEAD"]);
    // a ticked task with no review: plan-review-missing at the builder's tier, nothing past it
    let dir = feature_at(&root, Some(PLAN), None, "001-a");
    std::fs::write(
        dir.join("tasks.md"),
        TASKS.replace("- [ ] T01", "- [x] T01"),
    )
    .unwrap();
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "work"]);
    let range = format!("{base}..HEAD");
    let held = |batch: Option<&str>| super::super::push_holds(&root, &range, batch);
    assert_eq!(held(None), Vec::<serde_json::Value>::new());
    // a snapshot batch whose tier review is owed: its one row, no blocks
    l7r_shared::lane_log::write::append(
        &common,
        "u",
        "batch",
        &serde_json::json!({"batch": "lane-1", "mode": "snapshot", "changes": ["abc1234567"]}),
    )
    .unwrap();
    assert_eq!(
        held(Some("lane-1")),
        vec![
            serde_json::json!({"feature": "lane batch lane-1", "rule": "tier-review-owed", "blocks": []})
        ]
    );
    assert!(
        !super::super::tier_review_owed_for(&root, ReviewTier::DevelopToMain, Some("lane-1"))
            .is_empty()
    );
    // the builder's tier: push_held's row, as the push holds it
    let r = serde_json::json!({"review-tier": {"state": "builder"}, "hand-in-base": {"state": "staged"}});
    std::fs::write(root.join(l7r_shared::switches::FILE), r.to_string()).unwrap();
    assert_eq!(
        held(Some("lane-1")),
        vec![
            serde_json::json!({"feature": "specs/001-a", "rule": "plan-review-missing", "blocks": []})
        ]
    );
}
