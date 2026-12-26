// A run-list builder that stopped before building leaves its task held off; the task is offered again once the coordinator's filing onto
// `staging` changes it, or once `make pool-hold CLEAR=1` lifts the hold. Otherwise a task whose kind is mended within minutes waits out its
// four hours, and nobody can lift them.

use std::path::Path;

use l7r_queue::builder_queue::policy::early::standing;
use l7r_text::names::LANE_LOG;
use serde_json::json;

use super::World;
use crate::dispatch::builder::FIELD;
use crate::dispatch::run::{ended, DISPATCHED};
use crate::{log, moves};

// Asserts POOL_TREES_KEPT_BUSY.too_early_held_off.
#[test]
fn a_task_held_off_is_offered_again_once_it_is_changed_or_lifted() {
    let w = World::new("flow-too-early");
    let report = w.common.join("l7r-reports/900-T02.md");
    std::fs::create_dir_all(report.parent().unwrap()).unwrap();
    std::fs::write(&report, "STATE: 900 T02; stopped before building: a light tree, and it needs code\nFOR THE SESSION: its kind mended\n").unwrap();
    let stops = |run: &str| {
        let now = l7r_gate_core::record::repo::utc_now();
        let mv = json!({"move": DISPATCHED, "task": "900 T02", "run": run, "pid": 4242, "agent_log": format!("/a/{run}.log"), FIELD: "/pool/light1", "marker": run, "report": report.to_string_lossy()});
        log::append(&w.common, "2026-12-25T15:00:00Z", moves::MOVE, &mv).unwrap();
        ended(&w.common, &|_| None, &now, Path::new("/no-proc"));
    };
    let held = || standing(&w.common, &w.root, l7r_os::iso::now()).len();
    stops("one");
    let text = std::fs::read_to_string(w.common.join("l7r-lane").join(LANE_LOG)).unwrap();
    assert_eq!(held(), 1, "{text}");
    w.file_tasks(&|tree| super::retitled(tree, "its kind mended"));
    assert_eq!(held(), 0);
    stops("two");
    assert_eq!(held(), 1);
    let lift = || {
        let utc = l7r_gate_core::record::repo::utc_now();
        l7r_gate_task_brief::pool_hold::run(&w.root, "900 T02", "", true, &utc)
    };
    let said = lift().stdout;
    assert!(said.contains("lifted 900 T02 (held off"), "{said}");
    assert_eq!(held(), 0);
}
