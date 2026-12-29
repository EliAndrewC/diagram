// A run-list builder that stopped before building leaves its task held off; the task is offered again once the coordinator's filing onto
// `staging` changes it, once a later builder of it is briefed, or once `make pool-hold CLEAR=1` lifts the hold. Otherwise a task whose kind is mended within minutes waits out its
// four hours, and nobody can lift them.

use std::path::Path;

use karo_queue::builder_queue::policy::early::standing;
use karo_text::names::{LANE_LOG, POOL_LOG};
use serde_json::json;

use super::World;
use crate::dispatch::builder::FIELD;
use crate::dispatch::run::{ended, DISPATCHED};
use crate::{log, moves};

// Asserts POOL_TREES_KEPT_BUSY.too_early_held_off.
#[test]
fn a_task_held_off_is_offered_again_once_it_is_changed_or_lifted() {
    let w = World::new("flow-too-early");
    let report = w.common.join("karo-reports/900-T02.md");
    std::fs::create_dir_all(report.parent().unwrap()).unwrap();
    std::fs::write(&report, "STATE: 900 T02; stopped before building: a light tree, and it needs code\nFOR THE SESSION: its kind mended\n").unwrap();
    let stops = |run: &str| {
        let now = karo_gate_core::record::repo::utc_now();
        let mv = json!({"move": DISPATCHED, "task": "900 T02", "run": run, "pid": 4242, "agent_log": format!("/a/{run}.log"), FIELD: "/pool/light1", "marker": run, "report": report.to_string_lossy()});
        log::append(&w.common, "2026-12-25T15:00:00Z", moves::MOVE, &mv).unwrap();
        ended(&w.common, &|_| None, &now, Path::new("/no-proc"));
    };
    let held = || standing(&w.common, &w.root, karo_os::iso::now()).len();
    stops("one");
    let text = std::fs::read_to_string(w.common.join("karo-lane").join(LANE_LOG)).unwrap();
    assert_eq!(held(), 1, "{text}");
    w.file_tasks(&|tree| super::retitled(tree, "its kind mended"));
    assert_eq!(held(), 0);
    stops("two");
    assert_eq!(held(), 1);
    let lift = || {
        let utc = karo_gate_core::record::repo::utc_now();
        karo_gate_task_brief::pool_hold::run(&w.root, "900 T02", "", true, &utc)
    };
    let said = lift().stdout;
    assert!(said.contains("lifted 900 T02 (held off"), "{said}");
    assert_eq!(held(), 0);
    // a later builder of it, briefed by hand, ends the hold too, and make prioritize says one that stands
    stops("three");
    let first = || {
        let utc = karo_gate_core::record::repo::utc_now();
        karo_gate_task_brief::pool_hold::run::prioritize::run(&w.root, ("T02", "900", false), &utc)
    };
    let said = first().stdout;
    assert!(said.contains("900 T02 is NOT offered yet"), "{said}");
    let mut pool = std::fs::read_to_string(w.common.join(POOL_LOG)).unwrap_or_default();
    pool.push_str("{\"utc\": \"2999-01-01T00:00:00Z\", \"event\": \"brief\", \"tree\": \"/pool/light1\", \"detail\": \"900 T02\", \"kind\": \"fix\", \"hand\": true}\n");
    std::fs::write(w.common.join(POOL_LOG), pool).unwrap();
    assert_eq!(held(), 0);
    assert!(!first().stdout.contains("NOT offered"));
}

// A runner that a landing moved restarts once its sweeps end. Would catch the ends' sweep going on to its last builder first, promotion standing
// still meanwhile, and an end left unread being lost.
// Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
#[test]
fn a_stopping_runner_leaves_the_ends_it_has_not_read_to_the_next_one() {
    use crate::dispatch::run::{ends, ends_until, ENDED};
    let w = World::new("flow-ends-stopping");
    let by = karo_lane::tiers::By {
        why: "S1419",
        who: "test",
        utc: "2026-12-25T12:00:00Z",
    };
    karo_lane::tiers::set(&w.coordinator, karo_lane::tiers::RUN_DISPATCH, "runner", by).unwrap();
    for n in 1..=3 {
        let mv = json!({"move": DISPATCHED, "task": format!("900 T0{n}"), "run": "u", "pid": 4242, "agent_log": format!("/a/{n}.log"), "marker": "u"});
        log::append(&w.common, "2026-12-25T15:00:00Z", moves::MOVE, &mv).unwrap();
    }
    let read = || {
        let lines = log::read(&w.common);
        lines.iter().filter(|l| l["move"] == ENDED).count()
    };
    let now = karo_gate_core::record::repo::utc_now();
    let proc = Path::new("/no-proc");
    let _ = ends_until((&w.common, &|_| None), &now, proc, &|| true);
    assert_eq!(read(), 0);
    // stopped as it reads the first
    let _ = ends_until((&w.common, &|_| None), &now, proc, &|| read() == 1);
    assert_eq!(read(), 1);
    let _ = ends(&w.common, &|_| None, &now, proc);
    assert_eq!(read(), 3);
}
