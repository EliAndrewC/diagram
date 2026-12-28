// A PAGE THAT AN AGENT FILE REPEATS, THROUGH THE FLOW: a page of guidelines reaches `staging` with its copies as they were, T01's hand-in
// lands on it, and the promotion takes both with the copies written again (S1777).

use l7r_gate_core::ci::fixtures::put;
use l7r_gate_review_ledger::reviews::agent_sync::{stale, write, SYNC};

use super::{handed, World, DEVELOP, STAGING};

// Asserts AGENT_SHARED_PROMPT_IN_FILE.copy_written_at_promotion.
#[test]
fn a_page_s_copies_are_written_by_the_promotion_and_the_hand_in_lands_with_them() {
    let w = World::new("flow-copies");
    w.file_tasks(&|tree| {
        for (agent, sources) in SYNC {
            put(tree, agent, "The contract.\n");
            for s in *sources {
                put(tree, s, "rule one\n");
            }
        }
        write(tree, SYNC).unwrap();
    });
    assert!(w.promote());
    w.file_tasks(&|tree| put(tree, SYNC[0].1[0], "rule two\n"));
    handed(&w.hand_in());
    // the test that compares the two, as the tier's check
    assert!(w.promote_by(&|tree, _| i32::from(!stale(tree, SYNC).unwrap().is_empty())));
    assert_eq!(w.tip(DEVELOP), w.tip(STAGING));
    assert!(w.ticked_at(DEVELOP, "T01"));
}
