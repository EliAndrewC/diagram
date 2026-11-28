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
