// The heartbeat's wake (464 T160; against `develop` since 477 T744): the lane's work kept from `develop` past its ceiling wakes the
// wait once a ceiling; `origin/main` unmoved behind a `develop` ahead of it wakes nothing.

use std::cell::Cell;

use l7r_shared::lane_wake::heartbeat::HEARTBEAT_S;
use l7r_shared::tempdir::TempDir;

use super::super::{wait, Wait, FIXUP_STALL_S, SETTLE_S, STALL_S};
use super::{git, owed, tick, HOLD_S};
use crate::log;

// RED FIRST (464 T160, T158's part 3; 477 T744): `staging` ahead of `develop` untaken past the heartbeat's ceiling - no batch, no
// hand-in, no runner, so no line above would ever come (lane-43's 12 h) - wakes the wait with one line naming what the lane waits
// on, written as an `owed` line; a re-armed wait is quiet for the rest of that ceiling and says it again at the next.
#[test]
fn staging_untaken_past_the_ceiling_wakes_the_wait_once_a_ceiling() {
    let t = TempDir::new("lane-wake-heartbeat");
    git(t.path(), &["init", "-q"]);
    git(t.path(), &["commit", "-q", "--allow-empty", "-m", "main"]);
    let main = git(t.path(), &["rev-parse", "HEAD"]);
    git(t.path(), &["update-ref", "refs/remotes/origin/main", &main]);
    git(t.path(), &["update-ref", "refs/heads/develop", &main]);
    git(
        t.path(),
        &["commit", "-q", "--allow-empty", "-m", "validated"],
    );
    let tip = git(t.path(), &["rev-parse", "HEAD"]);
    git(t.path(), &["update-ref", "refs/heads/staging", &tip]);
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
            "lane: work has waited 120 minutes to reach develop ({})",
            &main[..10]
        )),
        "{first:?}"
    );
    assert!(
        first[0].contains("staging 1 commit(s) ahead of develop; the runner is not running"),
        "{first:?}"
    );
    assert_eq!(sleeps.get(), 0);
    let lane = log::read(&common).to_vec();
    let said = lane.iter().filter(|l| l["why"] == "heartbeat").count();
    assert_eq!(said, 1);
    // re-armed: quiet the rest of the second ceiling, said again at the third
    let again = wait(&w).unwrap();
    assert!(again[0].contains("has waited 180 minutes"), "{again:?}");
    let polls = sleeps.get();
    assert!((700..=720).contains(&polls), "{polls}");
}

// RED FIRST (464 T169, lane-45's f79): a dead runner over an open batch while `staging` stands untaken past its ceiling is said as the
// death first, after its grace - the heartbeat asked only when nothing is stranded, so the line naming the cause leads and the
// heartbeat fills the silence after it (the next wait), never a wake ahead of it.
#[test]
fn a_dead_runner_s_line_comes_before_the_heartbeat() {
    let t = TempDir::new("lane-wake-heartbeat-dead");
    git(t.path(), &["init", "-q"]);
    git(t.path(), &["commit", "-q", "--allow-empty", "-m", "main"]);
    let main = git(t.path(), &["rev-parse", "HEAD"]);
    git(t.path(), &["update-ref", "refs/remotes/origin/main", &main]);
    git(t.path(), &["update-ref", "refs/heads/develop", &main]);
    git(
        t.path(),
        &["commit", "-q", "--allow-empty", "-m", "validated"],
    );
    let tip = git(t.path(), &["rev-parse", "HEAD"]);
    git(t.path(), &["update-ref", "refs/heads/staging", &tip]);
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
            .to_vec()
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
    assert!(again[0].contains("has waited"), "{again:?}");
    assert_eq!(sleeps.get(), 6);
    assert_eq!(heartbeats(), 1);
}

// Main unmoved past the ceiling with no work on its way to `develop` - `staging` level with it, no batch, no hand-in - is quiet
// though `develop` stands ahead of main (477 T744: a report line, no wake): nothing is said, and the wait goes on to the next line.
#[test]
fn main_unmoved_past_the_ceiling_with_no_lane_work_says_nothing() {
    let t = TempDir::new("lane-wake-heartbeat-idle");
    git(t.path(), &["init", "-q"]);
    git(t.path(), &["commit", "-q", "--allow-empty", "-m", "main"]);
    let main = git(t.path(), &["rev-parse", "HEAD"]);
    git(t.path(), &["update-ref", "refs/remotes/origin/main", &main]);
    git(
        t.path(),
        &["commit", "-q", "--allow-empty", "-m", "promoted"],
    );
    let tip = git(t.path(), &["rev-parse", "HEAD"]);
    git(t.path(), &["update-ref", "refs/heads/develop", &tip]);
    git(t.path(), &["update-ref", "refs/heads/staging", &tip]);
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
        .to_vec()
        .iter()
        .filter(|l| l["why"] == "heartbeat")
        .count();
    assert_eq!(said, 0);
}

// 477 T744: the heartbeat stands back while a freeze of the tier is said and standing - a frozen `owed` line with no snapshot of
// the tier after it - and speaks again once a snapshot follows it, or where no frozen line was ever said.
#[test]
fn a_frozen_tier_said_and_standing_quiets_the_heartbeat_until_a_snapshot() {
    use serde_json::json;
    let frozen = json!({"event": "owed", "why": super::super::promotion::FROZEN});
    let snapshot = json!({"event": "snapshot", "tier": crate::snapshot::TIER});
    let other = json!({"event": "owed", "why": "heartbeat"});
    assert!(!super::super::frozen_said(&[]));
    assert!(!super::super::frozen_said(&[other.clone()]));
    assert!(super::super::frozen_said(&[
        snapshot.clone(),
        frozen.clone(),
        other
    ]));
    assert!(!super::super::frozen_said(&[frozen, snapshot]));
}

// 477 T750: under a deliberate stop - a recorded lane hold - `staging` untaken past the ceiling is still written as the
// heartbeat's line, once a ceiling, but `info`: the lane resting is the hold working, so it wakes no one.
#[test]
fn the_heartbeat_under_a_lane_hold_is_written_owing_nothing() {
    let t = TempDir::new("lane-wake-heartbeat-stopped");
    git(t.path(), &["init", "-q"]);
    git(t.path(), &["commit", "-q", "--allow-empty", "-m", "main"]);
    let main = git(t.path(), &["rev-parse", "HEAD"]);
    git(t.path(), &["update-ref", "refs/remotes/origin/main", &main]);
    git(t.path(), &["update-ref", "refs/heads/develop", &main]);
    git(
        t.path(),
        &["commit", "-q", "--allow-empty", "-m", "validated"],
    );
    let tip = git(t.path(), &["rev-parse", "HEAD"]);
    git(t.path(), &["update-ref", "refs/heads/staging", &tip]);
    let at: f64 = git(t.path(), &["log", "-1", "--format=%ct", &main])
        .parse()
        .unwrap();
    let common = t.path().join(".git");
    let hold = l7r_shared::lane_hold::Hold {
        utc: "2026-01-01T00:00:00Z".to_owned(),
        reason: "the GM's wind-down".to_owned(),
        who: "the coordinator".to_owned(),
        wind_down: false,
    };
    l7r_shared::lane_hold::write(&common, &hold).unwrap();
    let now = || at + 2.0 * HEARTBEAT_S + 10.0;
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
        sleep: &|_| {},
        alive: &alive,
        waiting: None,
        pool_idle: None,
        offer: None,
        drained: None,
        promotion: None,
        quiet: None,
    };
    let all = log::read(&common);
    assert!(super::super::beat(&w, &all, &all).unwrap());
    let beats: Vec<serde_json::Value> = log::read(&common)
        .iter()
        .filter(|l| l["why"] == "heartbeat")
        .cloned()
        .collect();
    assert_eq!(beats.len(), 1, "{beats:?}");
    assert_eq!(beats[0][l7r_shared::lane_wake::INFO], true);
}
