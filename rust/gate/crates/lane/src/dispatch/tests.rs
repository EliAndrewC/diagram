//! The runner's own dispatch (468 T78): nothing started at the knob's default; at `runner` the agent started detached with the
//! batch's marker, its end read as ended; and a moved line whose agent ended with no reply written again unmoved, once, which wakes.

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use l7r_shared::lane_wake::agent::lives;
use l7r_shared::lane_wake::take_unread;
use l7r_shared::tempdir::TempDir;
use l7r_shared::tiers::{set, By, LANE_DISPATCH};
use serde_json::json;

use super::{command, send, start, wake, PROGRAM};
use crate::log;

const BY: By = By {
    why: "the trial of 468 T78",
    who: "test",
    utc: "2026-12-02T12:00:00Z",
};

/// A clone at `dir`, its common directory made.
fn clone(tag: &str) -> (TempDir, PathBuf) {
    let t = TempDir::new(tag);
    let common = t.path().join(".git");
    std::fs::create_dir_all(&common).unwrap();
    (t, common)
}

/// Waits up to five seconds for `pid` to read as ended.
fn ended(pid: u32, batch: &str) -> bool {
    let start = Instant::now();
    while start.elapsed() < Duration::from_secs(5) {
        if !lives(Path::new("/proc"), u64::from(pid), batch) {
            return true;
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    false
}

/// Waits up to five seconds for the file at `log` to hold `words`.
fn said_within(log: &Path, words: &str) -> bool {
    let start = Instant::now();
    while start.elapsed() < Duration::from_secs(5) {
        if std::fs::read_to_string(log).is_ok_and(|t| t.contains(words)) {
            return true;
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    false
}

#[test]
fn the_command_is_the_tier_cycle_agent_headless_on_the_prompt() {
    let cmd = command("claude", "MODE review: CLONE=/c BATCH=lane-1 BUNDLE=/b.md");
    assert_eq!(
        cmd,
        [
            "claude",
            "-p",
            "MODE review: CLONE=/c BATCH=lane-1 BUNDLE=/b.md",
            "--agent",
            "tier-cycle",
            "--permission-mode",
            "bypassPermissions"
        ]
    );
}

#[test]
fn nothing_is_started_at_the_knob_s_default_and_the_agent_is_at_runner() {
    let (t, common) = clone("t78-send");
    let stub = t.path().join("stub");
    l7r_gate_core::write_executable(
        &stub,
        "#!/bin/sh\necho \"started $L7R_LANE_AGENT\"\nexec sleep 30\n",
    );
    let program = stub.to_string_lossy().into_owned();
    let env = |k: &str| (k == PROGRAM).then(|| program.clone());
    assert_eq!(send(&common, &env, "lane-9", "MODE review: x"), None);
    set(t.path(), LANE_DISPATCH, "runner", BY).unwrap();
    let sent = send(&common, &env, "lane-9", "MODE review: x").unwrap();
    assert!(sent.log.starts_with(common.join("l7r-lane/agents")));
    // the program started with the batch's marker, as it says itself (its liveness is read on a scratch `/proc` by the shared crate's
    // tests: on 2026-12-02 one whole-crate run under load read the stand-in already gone, `kill` finding no process, cause not found)
    assert!(said_within(&sent.log, "started lane-9"));
    let fields = sent.fields();
    assert_eq!(fields["moved"], true);
    assert_eq!(fields["pid"], sent.pid);
    let _ = std::process::Command::new("kill")
        .arg(sent.pid.to_string())
        .status();
    assert!(ended(sent.pid, "lane-9"));
    // a program that cannot start: no agent, the line the session's
    let none = |k: &str| (k == PROGRAM).then(|| "/no/such/program".to_owned());
    assert_eq!(send(&common, &none, "lane-9", "p"), None);
    assert_eq!(start(&common, "lane-9", &[]), None);
}

#[test]
fn an_agent_that_ended_with_no_reply_is_written_again_unmoved_once() {
    let (t, common) = clone("t78-wake");
    let proc = t.path().join("proc");
    log::append(
        &common,
        "2026-12-02T10:00:00Z",
        "batch",
        &json!({"batch": "lane-9", "changes": ["a"]}),
    )
    .unwrap();
    log::append(&common, "2026-12-02T10:01:00Z", "owed", &json!({"batch": "lane-9", "line": "lane: batch lane-9 waits - its tier review is owed", "review": "/r/lane-9.md", "moved": true, "pid": 4242, "agent_log": "/a/lane-9.log"})).unwrap();
    // the moved line wakes nothing
    assert!(take_unread(&common).is_empty());
    let made = wake(&common, "2026-12-02T10:30:00Z", &proc);
    assert_eq!(made.len(), 1);
    assert_eq!(made[0]["move"], "woke");
    assert_eq!(made[0]["agent_log"], "/a/lane-9.log");
    let lines = take_unread(&common);
    assert_eq!(lines.len(), 1);
    assert!(lines[0].starts_with("lane: the runner's tier-cycle agent ended with no reply recorded (its output: /a/lane-9.log) - lane: batch lane-9 waits"), "{}", lines[0]);
    // the line written again holds the batch for the review as the first did, and is no longer the runner's to wake
    let again = log::read(&common);
    let owed = again.iter().rev().find(|l| l["event"] == "owed").unwrap();
    assert_eq!(owed["review"], "/r/lane-9.md");
    assert!(owed.get("moved").is_none());
    assert!(wake(&common, "2026-12-02T10:31:00Z", &proc).is_empty());
}
