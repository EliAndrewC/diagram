// 477 T693: A WITHDRAWAL REAPS ITS BUILDER AT ONCE. 477 T687's run-list builder withdrew its task as already built at 03:45Z on
// 2026-12-17 (`make builder-done ALREADY_BUILT=`, a `withdrawn` line of the pool's log, its tree freed) and its process (pid
// 2920611) lived on in b2 until the 04:00:50 reap, the report's 900 s grace, while the runner's handout took b2 four times. Red
// on the old code: 1 of 1 (2026-12-17) - no reap within the grace. The pid is a stand-in this test started itself (fix.md).

use std::path::Path;

use l7r_gate_core::record::repo::utc_now;
use serde_json::json;

use super::{repo, within, Lingering};
use crate::dispatch::builder::FIELD;
use crate::dispatch::reap::{REAP, REAP_S};
use crate::dispatch::run::{outlived, DISPATCHED, WITHDRAWN};
use crate::{log, moves};

// Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
#[test]
fn a_run_builder_whose_task_is_withdrawn_is_reaped_once_its_report_is_written() {
    let (t, common) = repo("t693-withdrawn");
    let proc = Path::new("/proc");
    let a = Lingering::start("run-477-T687");
    let out = t.path().join("687.log");
    let reports = common.join("l7r-reports");
    std::fs::create_dir_all(&reports).unwrap();
    let report = reports.join("477-T687.md");
    let mv = json!({"move": DISPATCHED, "task": "477 T687", "run": "u", "pid": a.0, "agent_log": out.to_string_lossy(), FIELD: "/pool/b2", "marker": "run-477-T687", "report": report.to_string_lossy()});
    log::append(&common, "2026-12-17T03:30:00Z", moves::MOVE, &mv).unwrap();
    let pool = common.join(l7r_shared::builder_queue::LOG);
    let line = |utc: &str, tree: &str| {
        json!({"utc": utc, "event": "withdrawn", "tree": tree, "detail": "477 T687", "commit": "abc"}).to_string() + "\n"
    };
    // a withdrawal before its start, or in another tree, is none of its; its report written: within the grace, left
    let now = utc_now();
    std::fs::write(
        &pool,
        line("2026-12-17T03:00:00Z", "/pool/b2") + "{torn\n" + &line(&now, "/pool/b1"),
    )
    .unwrap();
    std::fs::write(&report, "STATE: stopped before building: already built\n").unwrap();
    assert!(outlived(&common, &utc_now(), proc, REAP_S).is_empty());
    // its own withdrawal: reaped now, not 900 s on
    let mut text = std::fs::read_to_string(&pool).unwrap();
    text.push_str(&line(&now, "/pool/b2"));
    std::fs::write(&pool, text).unwrap();
    // the clock read in whole seconds: one past the report's write
    std::thread::sleep(std::time::Duration::from_millis(1100));
    let made = outlived(&common, &utc_now(), proc, REAP_S);
    assert_eq!(made.len(), 1, "{made:?}");
    let got = (
        made[0]["move"].clone(),
        made[0]["pid"].clone(),
        made[0]["why"].clone(),
    );
    assert_eq!(got, (json!(REAP), json!(a.0), json!(WITHDRAWN)));
    assert!(within(|| !l7r_shared::lane_wake::agent::lives(
        proc,
        u64::from(a.0),
        "run-477-T687"
    )));
}

// Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
#[test]
fn a_withdrawn_builder_whose_report_is_unwritten_keeps_its_grace() {
    let (t, common) = repo("t693-unreported");
    let proc = Path::new("/proc");
    let a = Lingering::start("run-477-T688");
    let report = common.join("l7r-reports/477-T688.md");
    let mv = json!({"move": DISPATCHED, "task": "477 T688", "run": "u", "pid": a.0, "agent_log": t.path().join("o.log").to_string_lossy(), FIELD: "/pool/b3", "marker": "run-477-T688", "report": report.to_string_lossy()});
    log::append(&common, "2026-12-17T03:30:00Z", moves::MOVE, &mv).unwrap();
    let w = json!({"utc": utc_now(), "event": "withdrawn", "tree": "/pool/b3"});
    std::fs::write(
        common.join(l7r_shared::builder_queue::LOG),
        format!("{w}\n"),
    )
    .unwrap();
    // its last step, the report, still to come: not ended under it
    assert!(outlived(&common, &utc_now(), proc, REAP_S).is_empty());
    assert!(l7r_shared::lane_wake::agent::lives(
        proc,
        u64::from(a.0),
        "run-477-T688"
    ));
    drop(a);
}
