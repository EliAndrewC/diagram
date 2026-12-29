// The weekly soft cap's pause lets what is under way finish and starts no new task: the runner's walk names no run-list task for a free
// tree, but a lane repair the promotion owes is still its pick. Under the GM's own pause neither is, and with the pause lifted the repair
// comes first again. With the runner's builders on an API key with budget left, the soft cap's pause holds no listed task; the GM's still
// holds all. It asks the runner's pick alone, no outcome of git's, so it stands on `light.rs`'s described repository.

use karo_lane::pool_hold::{self, Pause};
use karo_lane::tiers;
use karo_queue::builder_queue::Verdict;
use karo_text::builder_pool::{self, Tree};
use serde_json::json;

use super::light::{world, World};

// The runner's pick for a free tree: its tasks, and whether it is a lane repair.
fn picked(w: &World) -> Option<(Vec<String>, bool)> {
    picked_on(w, false)
}

// [`picked`] with the runner's builders on an API key with budget left (`keyed`) or not.
fn picked_on(w: &World, keyed: bool) -> Option<(Vec<String>, bool)> {
    match karo_gate_lane_dispatch::offer::free_verdict_at(&w.common, &|_| false, 0, keyed) {
        Some(Verdict::Idle(i)) => Some((i.pick.tasks, i.pick.repair)),
        _ => None,
    }
}

// Asserts BUILDER_ACCOUNT_BY_KNOB.soft_cap_not_for_keys.
// Asserts POOL_TREES_KEPT_BUSY.soft_cap_starts_nothing.
#[test]
fn under_the_soft_cap_s_pause_the_runner_briefs_a_repair_but_no_listed_task() {
    let w = world("flow-soft-cap", &["T08 [kind: local/tooling] more code"]);
    let now = "2026-12-20T12:00:00Z";
    let listed = [("900 T08".to_owned(), None)];
    pool_hold::run::set(&w.common, &listed, ("the run", now), (false, 2, 10)).unwrap();
    let free = w.root.parent().unwrap().join("b2");
    std::fs::create_dir_all(&free).unwrap();
    let mut trees = builder_pool::read_all(&w.common);
    trees.push(Tree {
        tree: free,
        feature: String::new(),
        tasks: Vec::new(),
        since: String::new(),
    });
    builder_pool::write(&w.common, &trees).unwrap();
    // two builders' places, T01's and the free tree's
    let by = tiers::By {
        why: "the flow's second place",
        who: "t",
        utc: now,
    };
    let clone = karo_lane_facts::knobs::clone_of(&w.common);
    tiers::set(&clone, tiers::BUILDER_COUNT, "2", by).unwrap();
    assert_eq!(picked(&w), Some((vec!["T08".to_owned()], false)));
    // the soft cap's pause, at a figure no cap in force passes: the listed task is not offered
    let soft = Pause {
        reason: "the weekly soft cap (100%) is reached".to_owned(),
        utc: now.to_owned(),
        soft_cap: Some(karo_base::soft_cap::SoftCap {
            account: "499-t10-none".to_owned(),
            usage: 100.0,
            cap: 100.0,
            resets: None,
        }),
    };
    pool_hold::pause_as(&w.common, &soft).unwrap();
    assert_eq!(picked(&w), None);
    // the runner's builders on an API key with budget left, the soft cap's pause holds none of them
    assert_eq!(picked_on(&w, true), Some((vec!["T08".to_owned()], false)));
    // a repair the correctness tier filed is still the runner's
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
    let repair = crate::repairs::file_with(&w.common, now, &entry, &[]).unwrap();
    let log = |event: &str, fields: serde_json::Value| {
        crate::log::append(&w.common, now, event, &fields).unwrap();
    };
    log(
        "eject",
        json!({"batch": "check-3343", "change": "a72d", "repair": repair, "why": "red"}),
    );
    log(
        "owed",
        json!({"id": "check-3343", "why": "check-red", "repair": repair, "line": "red"}),
    );
    assert_eq!(picked(&w), Some((vec!["T29".to_owned()], true)));
    // the GM's own pause holds the repair too
    pool_hold::pause(&w.common, "the GM's stop", now).unwrap();
    assert_eq!(picked(&w), None);
    assert_eq!(picked_on(&w, true), None);
    // lifted: the repair first, as ever
    pool_hold::resume(&w.common).unwrap();
    assert_eq!(picked(&w), Some((vec!["T29".to_owned()], true)));
}
