// The run list's last task under way and a second tree free, the runner's sweep says once that the list is running dry, naming the work the
// GM's hold keeps back.

use l7r_base::builder_pool::{self, Tree};
use l7r_lane::pool_hold;
use l7r_lane::tiers::{set, By, RUN_DISPATCH};

use super::World;
use crate::dispatch::run::{dry::DRY, handouts, sized::SIZED};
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
    // 900 T01 holds its tree; T02 is the GM's to release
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

// The run list's first task over a brief's size: the runner's pick is the next one, its brief plain, and the sweep says once what holds the
// first.
#[test]
fn a_listed_task_over_a_brief_s_size_is_said_once_and_the_next_is_picked() {
    let w = World::new("flow-run-sized");
    w.file_tasks(&|text| {
        format!("{text}- [ ] T08 [measure] which, what, how, whether, which, what, how\n- [ ] T09 the next\n")
    });
    let now = "2026-12-20T15:36:43Z";
    let by = By {
        why: "the flow of 499 T17",
        who: "test",
        utc: now,
    };
    set(&w.coordinator, RUN_DISPATCH, "runner", by).unwrap();
    let listed = [("900 T08".to_owned(), None), ("900 T09".to_owned(), None)];
    pool_hold::run::set(&w.common, &listed, ("the flow", now), (false, 2, 10)).unwrap();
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
    let next = "make builder-brief T=T09 F=900 KIND=fix".to_owned();
    let picked = crate::dispatch::run::pick(&w.common, &[], false);
    assert_eq!(picked, Some(("900 T09".to_owned(), next)));
    // no program is named, so the sweep starts no builder
    let said = || {
        let made = handouts(&w.common, &|_| None, now);
        made.iter().filter(|l| l["move"] == SIZED).count()
    };
    assert_eq!((said(), said()), (1, 0));
}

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
    let far = l7r_records::features::waits::time("2999-01-01T00:00Z");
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
