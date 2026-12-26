// `make lane-stop`'s closing line, printed last and naming both runners, so that the one line `| tail -1` shows does not hide the lane's
// runner behind the correctness tier's.

use std::path::Path;

use crate::asks::tests::repo;
use l7r_gate_lane_base::check_lock;
use serde_json::json;

use super::{last_stop, outcome};
use crate::lane::tests::ask;
use crate::{log, runner};

// A stand-in runner of either tier on `common`, detached in a session of its own: its lock taken, its pid written, then asleep.
pub(crate) fn fake(common: &Path, lock: &str) {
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
    assert!(crate::locks::within(5.0, || {
        l7r_lane_facts::runner::holder_at(&path).is_some()
    }));
}

fn last_line(s: &str) -> &str {
    s.lines().last().unwrap_or("")
}

// Asserts LANE_STOPPED_BY_COMMAND.outcome_said_last.
#[test]
fn a_lane_runner_already_stopped_is_named_in_the_last_line_beside_the_tier_s_stop() {
    let dir = repo("lane-stop-last-line");
    let common = dir.path().join(".git");
    fake(&common, check_lock::LOCK);
    let tier = check_lock::holder(&common).unwrap();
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
    let said = ask(&["stop", "--now", "--tier", "lane"], dir.path());
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert_eq!(check_lock::holder(&common), Some(tier));
    let _ = runner::check::stop(&common, true, 5.0);
    let cut: String = why.chars().take(80).collect();
    assert_eq!(
        last_line(&said.stdout),
        format!("lane-stop: the lane's runner was not running (its last stop 2026-11-30T04:33:48Z: {cut}...); the correctness tier's runner left running (pid {tier})")
    );
    assert!(
        said.stdout.starts_with("lane: no runner\n"),
        "{}",
        said.stdout
    );
}

// Asserts LANE_STOPPED_BY_COMMAND.stopped_by_command.
// Asserts LANE_STOPPED_BY_COMMAND.outcome_said_last.
#[test]
fn both_live_runners_stopped_at_once_are_named_in_the_last_line() {
    let dir = repo("lane-stop-both");
    let common = dir.path().join(".git");
    fake(&common, crate::locks::LOCK);
    fake(&common, check_lock::LOCK);
    let (lane, tier) = (
        crate::locks::holder(&common).unwrap(),
        check_lock::holder(&common).unwrap(),
    );
    let said = super::stop(&common, true, None, 5.0);
    assert!(!crate::locks::held(&common));
    assert_eq!(
        last_line(&said.stdout),
        format!("lane-stop: the lane's runner stopped (pid {lane}); the correctness tier's runner stopped (pid {tier})")
    );
    // the stand-ins read no stop request: asked without NOW=1, each is named as asked and left running, then ended here
    fake(&common, crate::locks::LOCK);
    let lane = crate::locks::holder(&common).unwrap();
    let asked = super::stop(&common, false, None, 0.0);
    let _ = runner::stop(&common, true, 5.0);
    assert_eq!(
        last_line(&asked.stdout),
        format!("lane-stop: the lane's runner (pid {lane}) is asked to stop and ends after its batch in flight; the correctness tier's runner was not running (its last stop {}: make lane-stop NOW=1)", log::read(&common).to_vec().iter().rev().find(|l| l["tier"] == "check").unwrap()["utc"].as_str().unwrap())
    );
}

// Asserts LANE_STOPPED_BY_COMMAND.outcome_said_last.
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

// Asserts LANE_STOPPED_BY_COMMAND.outcome_said_last.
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

// The one runner `TIER=` names ends; the other's process, its check in flight and its lines of the log are untouched. Ending both would
// throw away the other's work in flight.
// Asserts LANE_STOPPED_BY_COMMAND.stopped_by_command.
// Asserts LANE_STOPPED_BY_COMMAND.outcome_said_last.
#[test]
fn the_runner_tier_names_is_stopped_and_the_other_s_check_goes_on() {
    let dir = repo("lane-stop-one");
    let common = dir.path().join(".git");
    fake(&common, crate::locks::LOCK);
    fake(&common, check_lock::LOCK);
    let (lane, tier) = (
        crate::locks::holder(&common).unwrap(),
        check_lock::holder(&common).unwrap(),
    );
    let said = ask(&["stop", "--now", "--tier", "lane"], dir.path());
    assert_eq!((said.code, said.stderr.as_str()), (0, ""));
    assert_eq!(
        last_line(&said.stdout),
        format!("lane-stop: the lane's runner stopped (pid {lane}); the correctness tier's runner left running (pid {tier})")
    );
    assert!(!crate::locks::held(&common));
    assert_eq!(check_lock::holder(&common), Some(tier));
    assert!(!log::read(&common).iter().any(|l| l["tier"] == "check"));
    // the other way: validation's runner stays
    fake(&common, crate::locks::LOCK);
    let lane = crate::locks::holder(&common).unwrap();
    let said = ask(&["stop", "--now", "--tier", "check"], dir.path());
    assert_eq!(
        last_line(&said.stdout),
        format!("lane-stop: the lane's runner left running (pid {lane}); the correctness tier's runner stopped (pid {tier})")
    );
    assert_eq!(crate::locks::holder(&common), Some(lane));
    // the gentle stop names one too: the lane's alone is asked
    let one = Some(crate::supervised::Which::Lane);
    let said = super::stop(&common, false, one, 0.0);
    assert!(said.stdout.ends_with("ends after its batch in flight\n"));
    assert!(!check_lock::stop_path(&common).exists());
    let _ = runner::stop(&common, true, 5.0);
}

// Asserts LANE_STOPPED_BY_COMMAND.tier_named.
#[test]
fn now_with_no_runner_named_stops_neither_and_says_what_each_would_lose() {
    let dir = repo("lane-stop-ask");
    let common = dir.path().join(".git");
    fake(&common, check_lock::LOCK);
    log::append(
        &common,
        "2026-12-20T09:37:00Z",
        "snapshot",
        &json!({"tier": "check", "id": "check-3369", "snapshot": "a", "changes": ["c"]}),
    )
    .unwrap();
    let at = l7r_os::iso::epoch("2026-12-20T10:00:30Z");
    let asked = super::now(&common, None, 5.0, at);
    assert_eq!((asked.code, asked.stdout.as_str()), (2, ""));
    assert_eq!(
        asked.stderr,
        "lane-stop: nothing stopped - NOW=1 ends one runner, and TIER= names it. What each would lose:\n  TIER=lane, validation: not running, nothing to lose\n  TIER=check, promotion: check-3369 (checking), 23 min in: thrown away, a new check cut at the next make lane-start\nRun: make lane-stop NOW=1 TIER=lane, or make lane-stop NOW=1 TIER=check\n"
    );
    assert!(check_lock::holder(&common).is_some());
    // with validation's runner alive too, its line says its own
    fake(&common, crate::locks::LOCK);
    let asked = ask(&["stop", "--now"], dir.path());
    assert!(asked
        .stderr
        .contains("TIER=lane, validation: no batch open, nothing to lose\n"));
    assert!(crate::locks::holder(&common).is_some());
    let _ = super::stop(&common, true, None, 5.0);
}
