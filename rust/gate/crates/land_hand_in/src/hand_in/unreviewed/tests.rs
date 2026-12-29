// The hand-in's notice of a feature with no plan review that its work changes: one line a feature, saying whether the plan gate will
// hold the batch for it, and nothing where the work brings none.

use karo_gate_core::ci::fixtures::{git, held_repo, put};

use std::path::Path;

use super::notice;

const HOME: &str = "specs/open/features/476-x";

// A repository at review-tier `builder` holding feature 476, its T04 ticked and T05 open, with no plan review: its root, and the
// base commit.
fn world() -> (karo_os::tempdir::TempDir, String) {
    let root = held_repo("hand-in-unreviewed");
    let record = serde_json::json!({"review-tier": {"state": "builder"}});
    karo_os::testkit::knobs::write(&root, &record.to_string());
    put(
        &root,
        "specs/open/features/476-x/plan.md",
        "# plan\n\n## T05 the bath\n\n- by the kitchen\n",
    );
    karo_gate_core::ci::fixtures::tasks(&root, HOME, &["T05 once R0 lands: the bath"]);
    karo_gate_core::ci::fixtures::tasks_done(&root, HOME, &["T04 the drain"]);
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "base"]);
    let base = git(&root, &["rev-parse", "HEAD"]);
    (root, base)
}

// The notice of the commit that makes `change` in the world.
fn told(change: impl Fn(&Path)) -> String {
    let (root, base) = world();
    change(&root);
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "work"]);
    let sha = git(&root, &["rev-parse", "HEAD"]);
    notice(&root, &base, &sha)
}

// Would catch the notice left unsaid, or saying the gate holds the batch where it asks no review, or naming no bundle where it does.
#[test]
fn a_feature_with_no_plan_review_the_work_changes_is_told_with_what_the_gate_will_do() {
    let head = "hand-in: NOTICE (a flag, not a refusal - the work is handed in): specs/open/features/476-x has no plan review and this work changes it; ";
    let held = told(|root| karo_gate_core::ci::fixtures::tick(root, HOME, &["T05"]));
    let bundle = held.starts_with(head) && held.ends_with("make plan-delta F=476\n");
    let refused = held.contains("the plan gate will refuse the batch carrying it (");
    assert!(bundle && refused, "{held}");
    let quiet = told(|root| {
        let own = root.join(HOME).join("tasks/F476.T05.md");
        karo_records::features::task_view::set_field(&own, "title", "the bath").unwrap();
    });
    assert_eq!(quiet, format!("{head}the plan gate asks none for this change, which ticks no task of it and changes no section of its plan\n"));
    // a commit that changes no feature is told of none
    let (root, base) = world();
    assert_eq!(notice(&root, &base, &base), "");
}
