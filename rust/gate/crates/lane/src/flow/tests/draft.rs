// 497 T22: a run-list builder that wrote its report while its checks ran is left by the runner's sweep until its real hand-in, then
// ended past the grace. On 2026-12-19 the sweep ended 497 T07's builder twice on such a draft, before any hand-in. Its report is dated
// a tick before its start, as the kernel's coarse file clock dates one written as a second turns (499 T43's repair r691).

use std::path::Path;

use l7r_gate_core::record::repo::utc_now;
use l7r_lane::lane_wake::agent;
use serde_json::json;

use super::{handed, World};
use crate::dispatch::reap::REAP_S;
use crate::dispatch::run::{outlived, DISPATCHED, REPORTED};
use crate::{log, moves};

#[test]
fn a_builder_s_draft_report_ends_nothing_until_its_hand_in() {
    use std::os::unix::process::CommandExt as _;
    let w = World::new("flow-draft");
    let mark = "run-900-T01";
    let mut builder = std::process::Command::new("sleep")
        .arg("300")
        .env(agent::ENV, mark)
        .process_group(0)
        .spawn()
        .unwrap();
    let pid = builder.id();
    let proc = Path::new("/proc");
    let lives = l7r_base::poll::until(
        std::time::Duration::from_secs(15),
        std::time::Duration::from_millis(10),
        || agent::lives(proc, u64::from(pid), mark),
    );
    let report = w.common.join("l7r-reports/900-T01.md");
    let mv = json!({"move": DISPATCHED, "task": "900 T01", "run": "u", "pid": pid, "agent_log": "/a/1.log", "marker": mark, "builder": w.tree.to_string_lossy(), "report": report.to_string_lossy()});
    let start = utc_now();
    log::append(&w.common, &start, moves::MOVE, &mv).unwrap();
    std::fs::create_dir_all(report.parent().unwrap()).unwrap();
    std::fs::write(
        &report,
        "STATE: 900 T01; NOT met: the hand-in is still open\nCHECKS: open.\nCOMMIT: open.\n",
    )
    .unwrap();
    let start = l7r_base::iso::parse(&start).unwrap();
    let dated = std::time::UNIX_EPOCH + std::time::Duration::from_secs_f64(start - 0.004);
    let file = std::fs::File::options().append(true).open(&report);
    file.unwrap().set_modified(dated).unwrap();
    let late = "2099-01-01T00:00:00Z";
    let draft = outlived(&w.common, late, proc, REAP_S);
    let said = w.hand_in();
    let made = outlived(&w.common, late, proc, REAP_S);
    // the test's own child, ended by the reap or here
    let _ = builder.kill();
    let _ = builder.wait();
    assert!(lives && draft.is_empty(), "{draft:?}");
    handed(&said);
    assert_eq!(made.len(), 1, "{made:?}");
    assert_eq!(made[0]["why"], REPORTED);
}
