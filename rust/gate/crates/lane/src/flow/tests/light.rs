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
        let v =
            l7r_gate_lane_dispatch::offer::free_verdict_at(&w.common, &|_| false, lights, false)?;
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

// 497 T09: a light task turned back at its hand-in is the runner's next pick for a RUST tree, no longer for a light one.
#[test]
fn a_light_task_turned_back_is_offered_to_the_rust_builders() {
    let w = World::new("flow-light-back");
    w.file_tasks(&|text| format!("{text}- [ ] T09 [kind: docs/tooling] a guide\n"));
    let names = [("900 T09".to_owned(), None)];
    let run = ("the run", "2026-12-19T18:00:00Z");
    l7r_lane::pool_hold::run::set(&w.common, &names, run, (false, 2, 10)).unwrap();
    let picked =
        || match l7r_gate_lane_dispatch::offer::free_verdict_at(&w.common, &|_| false, 2, false) {
            Some(Verdict::Idle(i)) => Some((i.pick.tasks, builder_pool::is_light(&i.tree))),
            _ => None,
        };
    assert_eq!(picked(), Some((vec!["T09".to_owned()], true)));
    let line = "{\"event\": \"light-back\", \"feature\": \"900\", \"tasks\": [\"T09\"], \"commit\": \"x\", \"ref\": \"y\"}\n";
    let log = w.common.join(l7r_base::names::POOL_LOG);
    let was = std::fs::read_to_string(&log).unwrap_or_default();
    std::fs::write(&log, was + line).unwrap();
    // 900 T01 holds the pool's one Rust tree: nothing to offer until it is freed
    assert_eq!(picked(), None);
    let mut trees = builder_pool::read_all(&w.common);
    for t in trees.iter_mut().filter(|t| t.tasks == ["T01"]) {
        t.feature.clear();
        t.tasks.clear();
    }
    builder_pool::write(&w.common, &trees).unwrap();
    assert_eq!(picked(), Some((vec!["T09".to_owned()], false)));
}

// 497 T72: with the Rust set full, the runner's pick for a light tree is named with its plain brief, which its own set's ranking passes;
// a pick below a task the runner holds back, its brief refused, carries the ground its brief is asked for.
#[test]
fn the_runner_s_pick_below_a_refused_one_is_briefed_on_its_ground() {
    let w = World::new("flow-light-ground");
    w.file_tasks(&|text| {
        format!("{text}- [ ] T08 [kind: local/tooling] more code\n- [ ] T09 [kind: docs/tooling] a guide\n- [ ] T10 [kind: docs/tooling] a second guide\n")
    });
    let names = ["900 T08", "900 T09", "900 T10"].map(|n| (n.to_owned(), None));
    let run = ("the run", "2026-12-20T08:00:00Z");
    l7r_lane::pool_hold::run::set(&w.common, &names, run, (false, 2, 10)).unwrap();
    let briefed = |back: &[String]| {
        let held = |p: &l7r_queue::handout::Pick| crate::dispatch::run::holds(back, p);
        let v = l7r_gate_lane_dispatch::offer::free_verdict_at(&w.common, &held, 2, false);
        let run = l7r_lane::pool_hold::run::read(&w.common).unwrap();
        crate::dispatch::run::of_verdict(v, &run)
    };
    let brief = |t: &str, ok: &str| {
        let cmd = format!("make builder-brief T={t} F=900 KIND=fix{ok}");
        Some((format!("900 {t}"), cmd))
    };
    assert_eq!(briefed(&[]), brief("T09", ""));
    let ok = " SCHED_OK=\"900 T09 refused by the handout\"";
    assert_eq!(briefed(&["900 T09".to_owned()]), brief("T10", ok));
}
