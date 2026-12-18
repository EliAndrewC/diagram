// 464 T58: `make lane-stop`'s closing line - printed last, naming both runners - so the line `| tail -1` shows can no longer hide
// the lane's runner behind the correctness tier's.

use std::path::Path;

use l7r_gate_core::ci::fixtures::repo;
use serde_json::json;

use super::{last_stop, outcome};
use crate::lane::tests::ask;
use crate::{log, runner};

// A stand-in runner of either tier on `common`, detached in a session of its own: its lock taken, its pid written, then asleep.
fn fake(common: &Path, lock: &str) {
    let script = common.join(format!("fake-{lock}"));
    l7r_gate_core::write_executable(
        &script,
        &format!(
            "#!/bin/sh\nexec 9<>\"{d}/l7r-lane/{lock}\"\nflock -w 1 9 || exit 0\necho $$ > \"{d}/l7r-lane/{lock}\"\nexec sleep 30\n",
            d = common.display()
        ),
    );
    std::fs::create_dir_all(common.join(log::DIR)).unwrap();
    std::process::Command::new("setsid")
        .arg("-f")
        .arg(&script)
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status()
        .unwrap();
    let path = common.join(log::DIR).join(lock);
    assert!(crate::locks::within(5.0, || crate::locks::holder_at(&path).is_some()));
}

fn last_line(s: &str) -> &str {
    s.lines().last().unwrap_or("")
}

#[test]
fn a_lane_runner_already_stopped_is_named_in_the_last_line_beside_the_tier_s_stop() {
    let dir = repo("lane-stop-last-line");
    let common = dir.path().join(".git");
    fake(&common, crate::check_lock::LOCK);
    let tier = crate::check_lock::holder(&common).unwrap();
    let why = format!(
        "error: lane: batch lane-31: make land's first pass refused {}",
        "x".repeat(100)
    );
    log::append(
        &common,
        "2026-11-30T04:33:48Z",
        "stop",
        &json!({"pid": 4_113_012, "why": why}),
    )
    .unwrap();
    let said = ask(&["stop", "--now"], dir.path());
    assert_eq!(said.code, 0, "{}", said.stderr);
    let cut: String = why.chars().take(80).collect();
    assert_eq!(
        last_line(&said.stdout),
        format!("lane-stop: the lane's runner was not running (its last stop 2026-11-30T04:33:48Z: {cut}...); the correctness tier's runner stopped (pid {tier})")
    );
    assert!(
        said.stdout.starts_with("lane: no runner\n"),
        "{}",
        said.stdout
    );
}

#[test]
fn both_live_runners_stopped_at_once_are_named_in_the_last_line() {
    let dir = repo("lane-stop-both");
    let common = dir.path().join(".git");
    fake(&common, crate::locks::LOCK);
    fake(&common, crate::check_lock::LOCK);
    let (lane, tier) = (
        crate::locks::holder(&common).unwrap(),
        crate::check_lock::holder(&common).unwrap(),
    );
    let said = ask(&["stop", "--now"], dir.path());
    assert!(!crate::locks::held(&common));
    assert_eq!(
        last_line(&said.stdout),
        format!("lane-stop: the lane's runner stopped (pid {lane}); the correctness tier's runner stopped (pid {tier})")
    );
    // the stand-ins read no stop request: asked without NOW=1, each is named as asked and left running, then ended here
    fake(&common, crate::locks::LOCK);
    let lane = crate::locks::holder(&common).unwrap();
    let asked = super::both(&common, false, 0.0);
    let _ = runner::stop(&common, true, 5.0);
    assert_eq!(
        last_line(&asked.stdout),
        format!("lane-stop: the lane's runner (pid {lane}) is asked to stop and ends after its batch in flight; the correctness tier's runner was not running (its last stop {}: make lane-stop NOW=1)", log::read(&common).to_vec().iter().rev().find(|l| l["tier"] == "check").unwrap()["utc"].as_str().unwrap())
    );
}

#[test]
fn each_outcome_reads_as_its_runner_s_state() {
    assert_eq!(
        outcome(Some(7), false, true, "batch", ""),
        "stopped (pid 7)"
    );
    assert_eq!(
        outcome(Some(7), true, true, "batch", ""),
        "(pid 7) still holds its lock after TERM and KILL - see make lane"
    );
    assert_eq!(
        outcome(Some(7), true, false, "snapshot", ""),
        "(pid 7) is asked to stop and ends after its snapshot in flight"
    );
    assert!(outcome(None, true, false, "batch", "")
        .starts_with("holds its lock with no pid written yet"));
    assert_eq!(
        outcome(None, false, false, "batch", " (x)"),
        "was not running (x)"
    );
}

#[test]
fn the_last_stop_is_each_tier_s_own_and_short_whys_are_quoted_whole() {
    let dir = repo("lane-stop-last");
    let common = dir.path().join(".git");
    assert_eq!(last_stop(&common, false), "");
    log::append(
        &common,
        "2026-11-30T01:00:00Z",
        "stop",
        &json!({"pid": 1, "why": "idle"}),
    )
    .unwrap();
    log::append(
        &common,
        "2026-11-30T02:00:00Z",
        "stop",
        &json!({"tier": "check", "pid": 2, "why": "make lane-stop"}),
    )
    .unwrap();
    log::append(&common, "2026-11-30T03:00:00Z", "start", &json!({"pid": 3})).unwrap();
    assert_eq!(
        last_stop(&common, false),
        " (its last stop 2026-11-30T01:00:00Z: idle)"
    );
    assert_eq!(
        last_stop(&common, true),
        " (its last stop 2026-11-30T02:00:00Z: make lane-stop)"
    );
    log::append(&common, "2026-11-30T04:00:00Z", "stop", &json!({"pid": 4})).unwrap();
    assert_eq!(
        last_stop(&common, false),
        " (its last stop 2026-11-30T04:00:00Z: )"
    );
}
