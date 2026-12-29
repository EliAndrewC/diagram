// A WITHDRAWAL REAPS ITS BUILDER AT ONCE. A withdrawal (`make builder-done ALREADY_BUILT=`, a `withdrawn` line of the pool's log)
// frees the builder's tree, so a builder left its report's 900 s grace would live on in a tree the runner hands out again. The
// pid is a stand-in this test started itself.

use karo_gate_core::record::repo::utc_now;
use serde_json::json;

use super::{lingering, repo};
use crate::dispatch::builder::FIELD;
use crate::dispatch::reap::{REAP, REAP_S};
use crate::dispatch::run::{outlived, DISPATCHED, WITHDRAWN};
use crate::{log, moves};

// Asserts LANE_AGENT_ENDED_BY_RUNNER.done_work_ends_it.
#[test]
fn a_run_builder_whose_task_is_withdrawn_is_reaped_once_its_report_is_written() {
    let (t, common) = repo("t693-withdrawn");
    let proc = &crate::dispatch::proc();
    let a = lingering("run-477-T687");
    let out = t.path().join("687.log");
    let reports = common.join("karo-reports");
    std::fs::create_dir_all(&reports).unwrap();
    let report = reports.join("477-T687.md");
    let mv = json!({"move": DISPATCHED, "task": "477 T687", "run": "u", "pid": a, "agent_log": out.to_string_lossy(), FIELD: "/pool/b2", "marker": "run-477-T687", "report": report.to_string_lossy()});
    log::append(&common, "2026-12-17T03:30:00Z", moves::MOVE, &mv).unwrap();
    let pool = common.join(karo_text::names::POOL_LOG);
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
    let after = karo_os::iso::utc(karo_os::iso::parse(&utc_now()).unwrap() as u64 + 2);
    let made = outlived(&common, &after, proc, REAP_S);
    assert_eq!(made.len(), 1, "{made:?}");
    let got = (
        made[0]["move"].clone(),
        made[0]["pid"].clone(),
        made[0]["why"].clone(),
    );
    assert_eq!(got, (json!(REAP), json!(a), json!(WITHDRAWN)));
    assert!(!karo_lane_facts::agent::lives(
        proc,
        u64::from(a),
        "run-477-T687"
    ));
}

// Asserts LANE_AGENT_ENDED_BY_RUNNER.done_work_ends_it.
#[test]
fn a_withdrawn_builder_whose_report_is_unwritten_keeps_its_grace() {
    let (t, common) = repo("t693-unreported");
    let proc = &crate::dispatch::proc();
    let a = lingering("run-477-T688");
    let report = common.join("karo-reports/477-T688.md");
    let mv = json!({"move": DISPATCHED, "task": "477 T688", "run": "u", "pid": a, "agent_log": t.path().join("o.log").to_string_lossy(), FIELD: "/pool/b3", "marker": "run-477-T688", "report": report.to_string_lossy()});
    log::append(&common, "2026-12-17T03:30:00Z", moves::MOVE, &mv).unwrap();
    let w = json!({"utc": utc_now(), "event": "withdrawn", "tree": "/pool/b3"});
    std::fs::write(common.join(karo_text::names::POOL_LOG), format!("{w}\n")).unwrap();
    // its last step, the report, still to come: not ended under it
    assert!(outlived(&common, &utc_now(), proc, REAP_S).is_empty());
    assert!(karo_lane_facts::agent::lives(
        proc,
        u64::from(a),
        "run-477-T688"
    ));
}
