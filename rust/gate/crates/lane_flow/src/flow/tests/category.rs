// A CATEGORY ON HOLD (`make pool-hold CATEGORY=`) THROUGH THE FLOW: its tasks are passed over when work is picked, one filed later too,
// and what is handed in meanwhile lands.

use karo_lane::pool_hold::category::{self, Category};
use karo_queue::builder_queue::Verdict;

use super::{World, DEVELOP, FEATURE};

// Would catch: a held category's task handed out, a task filed after the hold offered, or a hand-in of the category kept from landing.
// Asserts BUILDER_SCHEDULING_POLICY.category_held.
#[test]
fn a_task_of_a_held_category_is_passed_over_and_still_lands() {
    let w = World::new("flow-category");
    let listed = ["T02", "T03"].map(|t| (format!("{FEATURE} {t}"), None));
    let run = ("the run", "2026-12-25T18:00:00Z");
    karo_lane::pool_hold::run::set(&w.common, &listed, run, (false, 2, 10)).unwrap();
    let picked =
        || match karo_gate_lane_dispatch::offer::free_verdict_at(&w.common, &|_| false, 0, false) {
            Some(Verdict::Idle(i)) => Some(i.pick.tasks),
            _ => None,
        };
    let own = Category {
        name: "/tooling".to_owned(),
        reason: "maps first".to_owned(),
        utc: "2026-12-25T18:00:00Z".to_owned(),
        goes_on: false,
    };
    category::set(&w.common, &[own]).unwrap();
    // T01, at work when the hold was set, is handed in, and its tree stands free
    super::handed(&w.hand_in());
    assert_eq!(picked(), None);
    w.file_tasks(&|tree| {
        karo_gate_core::ci::fixtures::tasks(
            tree,
            super::SPEC,
            &["T03 [kind: local/tooling] filed later"],
        );
    });
    assert_eq!(picked(), None);
    let held = category::waiting(&w.common);
    assert_eq!(held, [("/tooling".to_owned(), 2)]);
    assert!(w.promote());
    assert!(w.ticked_at(DEVELOP, "T01"));
    category::clear(&w.common, &["/tooling".to_owned()]).unwrap();
    assert_eq!(picked(), Some(vec!["T02".to_owned()]));
}
