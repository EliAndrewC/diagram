// A HAND-IN THAT REWORDS A LINE OF A FEATURE WITH NO PLAN REVIEW (497 T71, lane-624's case): 494 T60's hand-in changed one open task's
// line of 476, whose plan was never reviewed, and the plan gate refused the lane's whole batch for it. The hand-in lands, its
// builder told of the feature, and the push gate asks no review of it.

use l7r_gate_core::ci::fixtures::{git, put};

use super::{handed, World, DEVELOP, SPEC, STAGING};

const OLD: &str = "specs/476-old";

#[test]
fn a_reworded_line_of_an_unreviewed_feature_is_told_at_the_hand_in_and_holds_no_push() {
    let w = World::new("flow-unreviewed");
    let by = l7r_lane::tiers::By {
        why: "the flow test asks the plan review",
        who: "t",
        utc: "2026-12-20T00:00:00Z",
    };
    let clone = l7r_lane::tiers::clone_of(&w.common);
    l7r_lane::tiers::set(&clone, l7r_lane::tiers::REVIEW_TIER, "builder", by).unwrap();
    // 900 holds a review's record, 476 none, its T01 ticked
    let tasks = "# Tasks\n\n- [x] T01 done\n- [ ] T02 once R0 lands: the arm\n";
    put(
        &w.tree,
        &format!("{SPEC}/plan-review.json"),
        "{\"blocks\": {}}\n",
    );
    put(&w.tree, &format!("{OLD}/tasks.md"), tasks);
    put(&w.tree, &format!("{OLD}/plan.md"), "# Plan - feature 476\n");
    put(&w.tree, &format!("{OLD}/spec.md"), super::SPEC_MD);
    git(&w.tree, &["add", "-A"]);
    git(&w.tree, &["commit", "-qm", "an old feature"]);
    let base = git(&w.tree, &["rev-parse", "HEAD"]);
    for r in [STAGING, DEVELOP] {
        git(&w.root, &["update-ref", r, &base]);
    }
    put(
        &w.tree,
        &format!("{OLD}/tasks.md"),
        &tasks.replace("once R0 lands:", "(waits: R0 lands)"),
    );
    let said = w.hand_in();
    handed(&said);
    let told = format!("hand-in: NOTICE (a flag, not a refusal - the work is handed in): {OLD} has no plan review and this work changes it; the plan gate asks none for this change");
    assert!(said.stdout.contains(&told), "{}", said.stdout);
    let owed = l7r_gate_plan::plan::unreviewed(&w.root, &format!("{base}..{STAGING}"), STAGING);
    assert_eq!(owed, [(OLD.to_owned(), None)]);
}
