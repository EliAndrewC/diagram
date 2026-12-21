// 497 T40: from 02:41Z on 2026-12-20 the status line read `7 / 6 builders active` with b9 held by 497 T29 for the correctness tier's
// repair r655: the run list's sweep started its builder, so the lane's log held its `run-dispatch` move and no moved `owed` line. Its
// tree stands outside the count until its hand-in, for the status line and the pool-idle Stop's count alike.

use l7r_base::builder_pool::{self, Tree};
use l7r_gate_core::ci::fixtures::put;
use l7r_gate_core::record::repo::utc_now;
use l7r_lane::tiers::{set, By, LANE_DISPATCH};
use serde_json::json;

use super::World;

#[test]
fn a_repair_the_run_list_started_is_no_builder_of_the_count_until_its_hand_in() {
    let w = World::new("flow-run-repair");
    let now = utc_now();
    let by = By {
        why: "the flow of 497 T40",
        who: "test",
        utc: &now,
    };
    set(&w.coordinator, LANE_DISPATCH, "runner", by).unwrap();
    let entry = crate::repairs::Entry {
        feature: "900-flow".to_owned(),
        tasks: vec!["T29".to_owned()],
        kind: "fix".to_owned(),
        ejected: vec!["a72d".to_owned()],
        batch: "check-3343".to_owned(),
        why: "red".to_owned(),
        units: vec!["rust/guard/run_state test".to_owned()],
        attempt: String::new(),
    };
    let repair = crate::repairs::file_with(&w.common, &now, &entry, &[]).unwrap();
    // six task builders at work (the world's T01 and five more), and b9 the repair's
    let pool = w.root.parent().unwrap().to_path_buf();
    let b9 = pool.join("b9");
    let tree = |name: &str, task: String| Tree {
        tree: pool.join(name),
        feature: super::FEATURE.to_owned(),
        tasks: vec![task],
        since: String::new(),
    };
    let mut trees = builder_pool::read_all(&w.common);
    trees.extend((2..7).map(|i| tree(&format!("b{i}"), format!("T1{i}"))));
    trees.push(tree("b9", "T29".to_owned()));
    builder_pool::write(&w.common, &trees).unwrap();
    let busy: String = trees
        .iter()
        .map(|t| json!({"t": now, "ev": "Phase", "clone": t.tree}).to_string() + "\n")
        .collect();
    put(&w.root, ".git/l7r-events/_unassigned.jsonl", &busy);
    let name = format!("900 T29 (repair {repair})");
    let log = |event: &str, fields: serde_json::Value| {
        crate::log::append(&w.common, &now, event, &fields).unwrap();
    };
    log(
        "eject",
        json!({"batch": "check-3343", "change": "a72d", "repair": repair, "why": "red"}),
    );
    log(
        "owed",
        json!({"id": "check-3343", "why": "check-red", "repair": repair, "line": "red"}),
    );
    // the status line's head, and the pool-idle Stop's count where it reaches seven
    let read = || {
        let line = crate::segment::line(&w.common, &w.root);
        let stop = l7r_lane::lane_wake::Reading::new(w.common.clone());
        (
            line.split_once(" / ").unwrap().0.to_owned(),
            l7r_queue::builder_queue::held_at(&stop, &builder_pool::read(&w.common), 7),
        )
    };
    assert_eq!(read(), ("7".to_owned(), Some(7)));
    log(
        "move",
        json!({"move": "run-dispatch", "task": name, "pid": 1, "agent_log": "/a/run.log", "builder": b9, "marker": "run-900-T29"}),
    );
    assert_eq!(read(), ("6 + 1fix".to_owned(), None));
}
