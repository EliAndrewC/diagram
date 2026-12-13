//! The heartbeat's wake (464 T160): `origin/main` unmoved past its ceiling while the lane has work wakes the wait once a ceiling.

use std::cell::Cell;

use l7r_shared::lane_wake::heartbeat::HEARTBEAT_S;
use l7r_shared::tempdir::TempDir;

use super::super::{wait, Wait, FIXUP_STALL_S, SETTLE_S, STALL_S};
use super::{git, owed, tick, HOLD_S};
use crate::log;

/// RED FIRST (464 T160, T158's part 3): `origin/main` unmoved past the heartbeat's ceiling while `develop` is ahead of it - no
/// batch, no hand-in, no runner, so no line above would ever come (464 T159's develop of filings only; lane-43's 12 h) - wakes the
/// wait with one line naming what the lane waits on, written as an `owed` line; a re-armed wait is quiet for the rest of that
/// ceiling and says it again at the next.
#[test]
fn main_unmoved_past_the_ceiling_with_develop_ahead_wakes_the_wait_once_a_ceiling() {
    let t = TempDir::new("lane-wake-heartbeat");
    git(t.path(), &["init", "-q"]);
    git(t.path(), &["commit", "-q", "--allow-empty", "-m", "main"]);
    let main = git(t.path(), &["rev-parse", "HEAD"]);
    git(t.path(), &["update-ref", "refs/remotes/origin/main", &main]);
    git(
        t.path(),
        &["commit", "-q", "--allow-empty", "-m", "file-staged"],
    );
    let tip = git(t.path(), &["rev-parse", "HEAD"]);
    git(t.path(), &["update-ref", "refs/heads/develop", &tip]);
    let at: f64 = git(t.path(), &["log", "-1", "--format=%ct", &main])
        .parse()
        .unwrap();
    let common = t.path().join(".git");
    let clock = Cell::new(at + 2.0 * HEARTBEAT_S + 10.0);
    let sleeps = Cell::new(0);
    let now = || clock.get();
    let sleep = |s: f64| {
        clock.set(clock.get() + s);
        sleeps.set(sleeps.get() + 1);
        tick(sleeps.get());
    };
    let alive = || false;
    let w = Wait {
        common: &common,
        poll_s: 5.0,
        grace_s: 30.0,
        stall_s: STALL_S,
        fixup_stall_s: FIXUP_STALL_S,
        hold_s: HOLD_S,
        heartbeat_s: HEARTBEAT_S,
        settle_s: SETTLE_S,
        now: &now,
        sleep: &sleep,
        alive: &alive,
        waiting: None,
        pool_idle: None,
        offer: None,
        drained: None,
        promotion: None,
        quiet: None,
    };
    let first = wait(&w).unwrap();
    assert_eq!(first.len(), 1, "{first:?}");
    assert!(
        first[0].starts_with(&format!(
            "lane: origin/main ({}) has not moved for 120 minutes",
            &main[..10]
        )),
        "{first:?}"
    );
    assert!(
        first[0].contains("develop 1 commit(s) ahead of origin/main; the runner is not running"),
        "{first:?}"
    );
    assert_eq!(sleeps.get(), 0);
    let lane = log::read(&common);
    let said = lane.iter().filter(|l| l["why"] == "heartbeat").count();
    assert_eq!(said, 1);
    // re-armed: quiet the rest of the second ceiling, said again at the third
    let again = wait(&w).unwrap();
    assert!(
        again[0].contains("has not moved for 180 minutes"),
        "{again:?}"
    );
    let polls = sleeps.get();
    assert!((700..=720).contains(&polls), "{polls}");
}

/// RED FIRST (464 T169, lane-45's f79): a dead runner over an open batch while `origin/main` stands past its ceiling is said as the
/// death first, after its grace - the heartbeat asked only when nothing is stranded, so the line naming the cause leads and the
/// heartbeat fills the silence after it (the next wait), never a wake ahead of it.
#[test]
fn a_dead_runner_s_line_comes_before_the_heartbeat() {
    let t = TempDir::new("lane-wake-heartbeat-dead");
    git(t.path(), &["init", "-q"]);
    git(t.path(), &["commit", "-q", "--allow-empty", "-m", "main"]);
    let main = git(t.path(), &["rev-parse", "HEAD"]);
    git(t.path(), &["update-ref", "refs/remotes/origin/main", &main]);
    git(
        t.path(),
        &["commit", "-q", "--allow-empty", "-m", "file-staged"],
    );
    let tip = git(t.path(), &["rev-parse", "HEAD"]);
    git(t.path(), &["update-ref", "refs/heads/develop", &tip]);
    let at: f64 = git(t.path(), &["log", "-1", "--format=%ct", &main])
        .parse()
        .unwrap();
    let common = t.path().join(".git");
    let line = |event: &str, fields: &serde_json::Value| {
        log::append(&common, "2026-11-28T03:00:00Z", event, fields).unwrap();
    };
    line(
        "start",
        &serde_json::json!({"pid": 7, "why": "make lane-start"}),
    );
    line(
        "batch",
        &serde_json::json!({"batch": "464-1", "changes": ["a1b2c3d4e5"]}),
    );
    let clock = Cell::new(at + 2.0 * HEARTBEAT_S + 10.0);
    let sleeps = Cell::new(0);
    let now = || clock.get();
    let sleep = |s: f64| {
        clock.set(clock.get() + s);
        sleeps.set(sleeps.get() + 1);
        tick(sleeps.get());
    };
    let alive = || false;
    let w = Wait {
        common: &common,
        poll_s: 5.0,
        grace_s: 30.0,
        stall_s: STALL_S,
        fixup_stall_s: FIXUP_STALL_S,
        hold_s: HOLD_S,
        heartbeat_s: HEARTBEAT_S,
        settle_s: SETTLE_S,
        now: &now,
        sleep: &sleep,
        alive: &alive,
        waiting: None,
        pool_idle: None,
        offer: None,
        drained: None,
        promotion: None,
        quiet: None,
    };
    let heartbeats = || {
        log::read(&common)
            .iter()
            .filter(|l| l["why"] == "heartbeat")
            .count()
    };
    let first = wait(&w).unwrap();
    assert_eq!(first.len(), 1, "{first:?}");
    assert!(
        first[0].starts_with("lane: the runner is not running and batch 464-1 is open"),
        "{first:?}"
    );
    // the grace: 30 s of 5 s polls, the first poll at once
    assert_eq!(sleeps.get(), 6);
    assert_eq!(heartbeats(), 0);
    // the death said, the silence after it is the heartbeat's: the re-armed wait says it at once
    let again = wait(&w).unwrap();
    assert!(again[0].contains("has not moved for"), "{again:?}");
    assert_eq!(sleeps.get(), 6);
    assert_eq!(heartbeats(), 1);
}

/// Main unmoved past the ceiling with no work on the lane - `develop` level with it, no batch, no hand-in - is an idle lane's quiet:
/// nothing is said, and the wait goes on to the next line that comes.
#[test]
fn main_unmoved_past_the_ceiling_with_no_lane_work_says_nothing() {
    let t = TempDir::new("lane-wake-heartbeat-idle");
    git(t.path(), &["init", "-q"]);
    git(t.path(), &["commit", "-q", "--allow-empty", "-m", "main"]);
    let main = git(t.path(), &["rev-parse", "HEAD"]);
    git(t.path(), &["update-ref", "refs/remotes/origin/main", &main]);
    git(t.path(), &["update-ref", "refs/heads/develop", &main]);
    let at: f64 = git(t.path(), &["log", "-1", "--format=%ct", &main])
        .parse()
        .unwrap();
    let common = t.path().join(".git");
    let clock = Cell::new(at + 2.0 * HEARTBEAT_S + 10.0);
    let sleeps = Cell::new(0);
    let now = || clock.get();
    let sleep = |s: f64| {
        clock.set(clock.get() + s);
        sleeps.set(sleeps.get() + 1);
        owed(&common, "another line");
    };
    let alive = || false;
    let w = Wait {
        common: &common,
        poll_s: 5.0,
        grace_s: 30.0,
        stall_s: STALL_S,
        fixup_stall_s: FIXUP_STALL_S,
        hold_s: HOLD_S,
        heartbeat_s: HEARTBEAT_S,
        settle_s: SETTLE_S,
        now: &now,
        sleep: &sleep,
        alive: &alive,
        waiting: None,
        pool_idle: None,
        offer: None,
        drained: None,
        promotion: None,
        quiet: None,
    };
    assert_eq!(wait(&w).unwrap(), vec!["another line".to_owned()]);
    assert_eq!(sleeps.get(), 1);
    let said = log::read(&common)
        .iter()
        .filter(|l| l["why"] == "heartbeat")
        .count();
    assert_eq!(said, 0);
}
