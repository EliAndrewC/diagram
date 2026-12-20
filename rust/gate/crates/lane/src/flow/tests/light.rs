// 497 T07: a light task listed beside a full Rust set is the runner's next pick, in a light tree made for it, and is held back by the
// light count alone; at a light count of 0 the full Rust set ends the walk, as before the set.

use l7r_base::builder_pool::{self, Tree};
use l7r_queue::builder_queue::Verdict;

use super::{World, FEATURE};

#[test]
fn a_light_task_listed_beside_a_full_rust_set_is_the_runner_s_next_pick() {
    let w = World::new("flow-light");
    w.file_tasks(&|text| {
        format!("{text}- [ ] T08 [kind: local/tooling] more code\n- [ ] T09 [kind: docs/tooling] a guide\n")
    });
    let names = [("900 T08".to_owned(), None), ("900 T09".to_owned(), None)];
    let run = ("the run", "2026-12-19T18:00:00Z");
    l7r_lane::pool_hold::run::set(&w.common, &names, run, (false, 2, 10)).unwrap();
    // 900 T01 holds the pool's one Rust tree
    let picked = |lights: usize| {
        let v = l7r_gate_lane_dispatch::offer::free_verdict_at(&w.common, &|_| false, lights)?;
        let Verdict::Idle(i) = v else { return None };
        Some((i.pick.tasks, i.tree))
    };
    assert_eq!(picked(0), None);
    let light = |n: &str| w.root.join(l7r_base::layout::WORKTREES).join(n);
    assert_eq!(picked(2), Some((vec!["T09".to_owned()], light("light1"))));
    // two light builders at work: its own count, not the Rust one, holds it back
    let mut trees = builder_pool::read_all(&w.common);
    trees.extend(["light1", "light2"].map(|n| Tree {
        tree: light(n),
        feature: FEATURE.to_owned(),
        tasks: vec![format!("T1{}", &n[5..])],
        since: "2026-12-19T18:00:00Z".to_owned(),
    }));
    builder_pool::write(&w.common, &trees).unwrap();
    assert_eq!(picked(2), None);
    assert_eq!(picked(3).map(|(_, tree)| tree), Some(light("light3")));
}
