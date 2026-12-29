// The heartbeat's wake: the lane's work kept from `develop` past its ceiling wakes the wait once a period, and `origin/main`
// unmoved behind a `develop` ahead of it wakes nothing.

use std::cell::Cell;

use karo_gate_task_tree::told;
use karo_lane::lane_wake::heartbeat::HEARTBEAT_S;

use super::super::{wait, Wait, FIXUP_STALL_S, SETTLE_S, STALL_S};
use super::{git, owed, tick, HOLD_S};
use crate::log;

// `staging` ahead of `develop` and untaken past the heartbeat's ceiling, with no batch, no hand-in and no runner, so that no
// other line would ever come: the wait wakes with one line that names what the lane waits on, written as an `owed` line. A wait
// started again is quiet for the rest of that period and says it again at the next.
#[test]
fn staging_untaken_past_the_ceiling_wakes_the_wait_once_a_ceiling() {
    let t = told::dir("lane-wake-heartbeat");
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
        heartbeat: None,
        settle_s: SETTLE_S,
        now: &now,
        sleep: &sleep,
        alive: &alive,
        waiting: &Vec::new,
        offer: None,
        drained: None,
        briefs: &Vec::new,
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

// A dead runner over an open batch, while `staging` stands untaken past its ceiling, is said first, after its grace. The
// heartbeat is asked only when nothing is stranded, so the line naming the cause leads and the heartbeat comes only at the next
// wait.
#[test]
fn a_dead_runner_s_line_comes_before_the_heartbeat() {
    let t = told::dir("lane-wake-heartbeat-dead");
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
        heartbeat: None,
        settle_s: SETTLE_S,
        now: &now,
        sleep: &sleep,
        alive: &alive,
        waiting: &Vec::new,
        offer: None,
        drained: None,
        briefs: &Vec::new,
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

// Main unmoved past the ceiling, with no work on its way to `develop` (`staging` level with it, no batch, no hand-in), says
// nothing, though `develop` stands ahead of main: the wait goes on to the next line.
#[test]
fn main_unmoved_past_the_ceiling_with_no_lane_work_says_nothing() {
    let t = told::dir("lane-wake-heartbeat-idle");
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
        heartbeat: None,
        settle_s: SETTLE_S,
        now: &now,
        sleep: &sleep,
        alive: &alive,
        waiting: &Vec::new,
        offer: None,
        drained: None,
        briefs: &Vec::new,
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

// The heartbeat stands back once the watchdog has said promotion idle, until the tier takes a snapshot after it.
#[test]
fn promotion_idle_said_quiets_the_heartbeat_until_a_snapshot() {
    use crate::watchdog::{idle, record};
    use serde_json::json;
    let t = told::dir("lane-wake-idle-said");
    std::fs::create_dir_all(karo_text::names::lane_dir(t.path())).unwrap();
    let snapshot = |utc: &str| [json!({"utc": utc, "event": "snapshot", "tier": "check"})];
    let before = snapshot("1970-01-01T00:01:00Z");
    assert!(!idle::said_since(t.path(), &before));
    let wake = |at: u32, kind: &str| json!({"t": at, "event": "wake", "found": [{"kind": kind}]});
    record(t.path(), &wake(90, idle::IDLE)).unwrap();
    record(t.path(), &wake(95, "slow-run")).unwrap();
    assert!(idle::said_since(t.path(), &before));
    assert!(idle::said_since(t.path(), &[]));
    assert!(!idle::said_since(
        t.path(),
        &snapshot("1970-01-01T00:02:00Z")
    ));
}

// Under a recorded lane hold, `staging` untaken past the ceiling is still written as the heartbeat's line, once a period, but as
// `info`: the lane rests by choice, so it wakes no one. A hold that promotion ran under holds it no more.
// Asserts COORDINATOR_KEPT_AWAKE.deliberate_stop.
#[test]
fn the_heartbeat_under_a_lane_hold_is_written_owing_nothing() {
    let t = told::dir("lane-wake-heartbeat-stopped");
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
    let hold = karo_lane::lane_hold::Hold {
        utc: "2026-01-01T00:00:00Z".to_owned(),
        reason: "the GM's wind-down".to_owned(),
        who: "the coordinator".to_owned(),
        wind_down: false,
    };
    karo_lane::lane_hold::write(&common, &hold).unwrap();
    let clock = std::cell::Cell::new(at + 2.0 * HEARTBEAT_S + 10.0);
    let now = || clock.get();
    let alive = || false;
    let w = Wait {
        common: &common,
        poll_s: 5.0,
        grace_s: 30.0,
        stall_s: STALL_S,
        fixup_stall_s: FIXUP_STALL_S,
        hold_s: HOLD_S,
        heartbeat_s: HEARTBEAT_S,
        heartbeat: None,
        settle_s: SETTLE_S,
        now: &now,
        sleep: &|_| {},
        alive: &alive,
        waiting: &Vec::new,
        offer: None,
        drained: None,
        briefs: &Vec::new,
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
    assert_eq!(beats[0][karo_lane::lane_wake::INFO], true);
    // promotion ran after the hold was placed, so the hold is none of its own and the next period's line owes
    let ran = serde_json::json!({"tier": "check"});
    log::append(&common, "2026-01-01T00:00:01Z", "start", &ran).unwrap();
    clock.set(clock.get() + HEARTBEAT_S);
    let all = log::read(&common);
    assert!(super::super::beat(&w, &all, &all).unwrap());
    let last = log::read(&common).last().cloned().unwrap();
    assert_eq!(last["why"], "heartbeat");
    assert!(last.get(karo_lane::lane_wake::INFO).is_none(), "{last}");
}
