// A run-list builder that stopped before building, too early, leaves its task held off, or the runner would brief it again at
// once for the next builder to find too early. One `run-early` move is written at its end beside the end's own, and the ranking
// passes the task over until its time (`karo_queue`'s `policy::early`).

use serde_json::json;

use super::repo;
use crate::dispatch::builder::FIELD;
use crate::dispatch::run::{ended, DISPATCHED, ENDED};
use crate::{log, moves};
use karo_queue::builder_queue::policy::early::{standing, EARLY};

// Asserts POOL_TREES_KEPT_BUSY.too_early_held_off.
#[test]
fn a_builder_that_stopped_too_early_leaves_its_task_held_off() {
    let (t, common) = repo("t73-ended");
    let proc = t.path().join("proc");
    let reports = common.join("karo-reports");
    std::fs::create_dir_all(&reports).unwrap();
    let report = reports.join("499-T63.md");
    std::fs::write(&report, "STATE: 499 T63; stopped before building: too early, not before 2999-01-01T00:00Z; tree released\nFOR THE SESSION: brief it again no earlier than that\n").unwrap();
    let mv = json!({"move": DISPATCHED, "task": "499 T63", "run": "u", "pid": 4242, "agent_log": "/a/63.log", FIELD: "/pool/b3", "marker": "run-499-T63", "report": report.to_string_lossy()});
    log::append(&common, "2026-12-21T02:00:00Z", moves::MOVE, &mv).unwrap();
    let made = ended(
        &common,
        &crate::dispatch::tests::no_env,
        "2026-12-21T02:12:00Z",
        &proc,
    );
    assert_eq!(made.len(), 2, "{made:?}");
    let named = |m: &str| {
        log::read(&common)
            .to_vec()
            .into_iter()
            .filter(|l| l["move"] == m)
            .collect::<Vec<_>>()
    };
    assert_eq!(named(ENDED).len(), 1);
    let early = named(EARLY);
    assert_eq!(early.len(), 1);
    // no box of it is read here, so nothing is kept to tell a change by
    assert!(early[0]["reads"].is_null());
    assert_eq!(early[0]["until"], json!("2999-01-01T00:00:00Z"));
    // its own builder was briefed after the pass that read its end had begun: that brief ends no hold
    let brief = json!({"utc": "2026-12-21T02:12:01Z", "event": "brief", "detail": "499 T63"});
    std::fs::write(common.join("builder-pool.log"), format!("{brief}\n")).unwrap();
    let held = standing(&common, t.path(), karo_os::iso::now());
    assert_eq!(held.len(), 1);
    assert_eq!(held[0].why, "its run-list builder stopped before building (too early, not before 2999-01-01T00:00Z): held off not before 2999-01-01T00:00:00Z");
}
