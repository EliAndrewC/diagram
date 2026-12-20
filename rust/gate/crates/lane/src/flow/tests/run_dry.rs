// 489 T73: the run list's last task under way and a second tree free, the runner's sweep says once that the list is running dry,
// naming the work the GM's hold keeps back.

use l7r_base::builder_pool::{self, Tree};
use l7r_lane::pool_hold;
use l7r_lane::tiers::{set, By, RUN_DISPATCH};

use super::World;
use crate::dispatch::run::{dry::DRY, handouts};
use crate::log;

#[test]
fn a_tree_free_past_the_list_s_last_task_is_said_once_with_the_held_work() {
    let w = World::new("flow-run-dry");
    let now = "2026-12-18T05:00:00Z";
    let by = By {
        why: "the flow of 489 T73",
        who: "test",
        utc: now,
    };
    set(&w.coordinator, RUN_DISPATCH, "runner", by).unwrap();
    // 900 T01 holds its tree; T02 is the GM's to release, as 490 T01 was from 09:06Z to 13:10Z on 2026-12-18
    let listed = [("900 T01".to_owned(), None), ("900 T02".to_owned(), None)];
    pool_hold::run::set(&w.common, &listed, ("the flow", now), (false, 2, 10)).unwrap();
    pool_hold::set(&w.common, &["900 T02".to_owned()], "the GM's talk", now).unwrap();
    let sweep = || handouts(&w.common, &|_| None, now);
    assert!(sweep().is_empty());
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
    let made = sweep();
    let line = made[0]["line"].as_str().unwrap();
    assert!(
        line.contains("0 task(s) it can start for 1 free tree(s)")
            && line.contains("1 more task(s)"),
        "{line}"
    );
    assert!(sweep().is_empty());
    let dry = log::read(&w.common)
        .iter()
        .filter(|l| l["move"] == DRY)
        .count();
    assert_eq!(dry, 1);
}
