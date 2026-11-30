//! The review tier at the push and at `make decide` (461 T173): past the builder's, no plan review is owed at the push and no
//! section of a task at `make decide`; at `builder` both as before.

use super::{feature_at, git, repo, repo_at, run, PLAN, TASKS};

#[test]
fn past_the_builder_s_review_tier_the_push_owes_no_plan_review_and_decide_no_section() {
    for tier in ["develop-to-main", "staged-to-develop"] {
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

/// 464 T09: at the push the lane makes for a snapshot batch, its tier review owed or red is a row; green, an `origin` batch, no
/// batch named, the builder's tier or the hand-in base not `staged` owe nothing.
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
        super::super::tier_review_owed_for(&root, ReviewTier::StagedToDevelop, Some("lane-1"))
            .is_empty()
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
