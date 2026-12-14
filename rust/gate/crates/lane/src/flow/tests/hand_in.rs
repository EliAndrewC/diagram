//! CASE 1, THE HAND-IN WITH ITS TICK (486 T01; spec US3 scenario 1, SC-001): a builder's hand-in puts ONE commit on `staging`
//! holding its work, its box ticked and the tick's archive move. Red on e935ac6d06's code: the hand-in commits the work alone, and
//! the box waits for the promotion's tick on `develop` (477 T198) - the tick written apart from the work it records. Green since
//! 486 T05 (`land`'s `hand_in/own_tick.rs`), with the refusal its tick may give (SC-005) and the ticks after it that meet the box
//! already ticked (plan D11).

use l7r_gate_core::ci::fixtures::{git, put};

use super::{handed, World, DEVELOP, SPEC, STAGING, WORK};

#[test]
fn a_hand_in_puts_its_work_its_ticked_box_and_its_archive_move_on_staging_in_one_commit() {
    let w = World::new("flow-hand-in");
    let was = w.tip(STAGING);
    assert!(!w.ticked_at(&was, "T01"));
    handed(&w.hand_in());
    let tip = w.tip(STAGING);
    // one commit on `staging`: its parent the tip the hand-in found
    assert_eq!(w.tip(&format!("{tip}^")), was);
    let changed = w.changed(&tip);
    assert!(changed.contains(&WORK.to_owned()), "{changed:?}");
    // the box ticked and moved to the archive in that same commit, T02 left open
    let tasks = w.tasks_at(&tip);
    assert!(w.ticked_at(&tip, "T01"), "{changed:?}\n{tasks}");
    assert!(!w.ticked_at(&tip, "T02"));
}

/// SC-005 (FR-002): a hand-in whose task has no CLEAR plan review - review-tier `builder`, its section filled and never reviewed -
/// is refused by its tick: nothing committed, `staging` where it stood, the work back in the tree uncommitted and its box open.
#[test]
fn a_hand_in_whose_task_has_no_clear_plan_review_is_refused_and_staging_is_unchanged() {
    let w = World::new("flow-hand-in-refused");
    let by = l7r_shared::tiers::By {
        why: "the flow test asks the plan review",
        who: "t",
        utc: "2026-12-14T00:00:00Z",
    };
    let clone = l7r_shared::tiers::clone_of(&w.common);
    l7r_shared::tiers::set(&clone, l7r_shared::tiers::REVIEW_TIER, "builder", by).unwrap();
    let section = "# Plan - feature 900, the flow test's feature\n\n## Task sections\n\n### T01 (the flow's first task)\n\n- **Approach**: the flow's work, written and never reviewed.\n";
    put(&w.tree, &format!("{SPEC}/plan.md"), section);
    let was = w.tip(STAGING);
    let said = w.hand_in();
    assert_eq!(said.code, 2, "{}\n{}", said.stdout, said.stderr);
    assert!(
        said.stderr
            .contains("hand-in: refused by the tick - nothing committed"),
        "{}",
        said.stderr
    );
    assert_eq!(w.tip(STAGING), was);
    // the work and the section still in the tree, uncommitted; the box open there
    let status = git(&w.tree, &["status", "--porcelain"]);
    assert!(status.contains("notes/"), "{status}");
    let open = std::fs::read_to_string(w.tree.join(format!("{SPEC}/tasks.md"))).unwrap();
    assert!(open.contains("- [ ] T01 "), "{open}");
}

/// Plan D11: from the hand-in carrying its tick until 486 T06 and T07 land, the promotion's tick and the landing's meet the box
/// already ticked - each passes it over, never refused, no `owed` tick line written, and main lands it ticked once.
#[test]
fn the_promotion_and_the_landing_pass_over_a_box_the_hand_in_ticked() {
    let w = World::new("flow-hand-in-ticked");
    handed(&w.hand_in());
    let hand_in = w.tip(STAGING);
    assert!(w.promote());
    let develop = w.tip(DEVELOP);
    assert!(w.ticked_at(&develop, "T01"), "{}", w.tasks_at(&develop));
    let lane = std::fs::read_to_string(w.common.join("l7r-lane/lane.jsonl")).unwrap_or_default();
    assert!(!lane.contains("promotion-tick"), "{lane}");
    assert!(!lane.contains("tick_why"), "{lane}");
    // no tick commit of the promotion's: develop's tree changes no task line of the hand-in's
    let moved = git(
        &w.root,
        &["diff", "--name-only", &hand_in, &develop, "--", SPEC],
    );
    assert_eq!(moved, "");
    let landed = w.land();
    assert_eq!(landed.code, 0, "{}\n{}", landed.stdout, landed.stderr);
    let main = w.tip("refs/remotes/origin/main");
    assert!(w.ticked_at(&main, "T01"), "{}", w.tasks_at(&main));
    assert_eq!(w.taken_at(&main), Vec::<String>::new());
}
