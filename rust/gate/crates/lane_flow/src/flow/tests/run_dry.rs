// What the runner's sweep does with a listed task held until a time.

use karo_lane::pool_hold;
use karo_lane::tiers::{set, By, RUN_DISPATCH};
use karo_text::builder_pool::{self, Tree};

use super::World;
use crate::dispatch::run::handouts;

// A listed task held until a time still ahead (`make pool-hold UNTIL=`) is handed to no builder, and is not said to wait on
// the GM's word. On 2026-12-21 501 T24 and T40, their dates in prose, were handed out for a builder to stop on.
#[test]
fn a_listed_task_held_until_a_time_is_handed_out_to_no_builder() {
    let w = World::new("flow-held-until");
    let now = "2026-12-21T05:00:00Z";
    let by = By {
        why: "the flow of 501 T51",
        who: "test",
        utc: now,
    };
    set(&w.coordinator, RUN_DISPATCH, "runner", by).unwrap();
    // T01 holds its tree, so the list has T02 alone for the tree added free
    let listed = [("900 T01".to_owned(), None), ("900 T02".to_owned(), None)];
    pool_hold::run::set(&w.common, &listed, ("the flow", now), (false, 2, 10)).unwrap();
    let far = karo_records::features::waits::time("2999-01-01T00:00Z");
    let names = ["900 T02".to_owned()];
    pool_hold::set_until(&w.common, &names, ("days of samples", now), far).unwrap();
    let free = w.root.parent().unwrap().join("t02");
    std::fs::create_dir_all(&free).unwrap();
    let mut trees = builder_pool::read_all(&w.common);
    trees.push(Tree {
        tree: free,
        feature: String::new(),
        tasks: Vec::new(),
        since: String::new(),
    });
    builder_pool::write(&w.common, &trees).unwrap();
    let made = handouts(&w.common, &|_| None, now);
    let line = made[0]["line"].as_str().unwrap();
    let said = line.contains(" - 0 task(s) it can start") && line.contains("; 0 more task(s)");
    assert!(said, "{line}");
}
