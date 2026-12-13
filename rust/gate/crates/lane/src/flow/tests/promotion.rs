//! CASE 2, THE PROMOTION (486 T01; spec US3 scenario 2, SC-002): the correctness tier's promotion moves `develop` to the hand-in, and
//! no commit of its own changes a tracked file - a merge it makes adds no change of its own - so the box is ticked on `develop`
//! because the hand-in's commit is there. Red on e935ac6d06's code: the promotion ticks the box on `develop` in a commit of its own
//! (`snapshot/promoted.rs`, 477 T198), the second writer of the task's state.

use l7r_gate_core::ci::fixtures::git;

use super::{handed, World, DEVELOP, STAGING};

#[test]
#[ignore = "red until 486 T06: the promotion ticks the box on develop in a commit of its own, the hand-in's commit holding no tick"]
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
