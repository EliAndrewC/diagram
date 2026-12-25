// The wakes that owe nothing: an `owed` line written `info` - a batch landed, main fast-forwarded, a heartbeat while the lane's
// log still moves - ends no wait. It stays past the mark and is summed up in one line with the next line that asks something of
// the session.

use std::cell::Cell;

use l7r_gate_task_tree::told;
use l7r_lane::lane_wake::heartbeat::HEARTBEAT_S;
use serde_json::json;

use super::super::{wait, Wait, FIXUP_STALL_S, SETTLE_S, STALL_S};
use super::{git, line, nothing, owed, run, tick, HOLD_S};
use crate::log;

// A landed batch's line, written `info`, wakes nothing; the next owed line wakes the wait, the landed one summed up before it.
// Asserts COORDINATOR_KEPT_AWAKE.woken_only_to_act.
#[test]
fn an_informational_line_wakes_nothing_and_rides_with_the_next_owed_line() {
    let t = told::dir("lane-wake-info");
    let c = t.path();
    let landed = "lane: batch lane-130 landed - 468 T126 (1 change(s), 2 run(s), 3.5 minutes)";
    line(
        c,
        "owed",
        &json!({"batch": "lane-130", "info": true, "line": landed}),
    );
    let ff = "lane: batch lane-133 fast-forwarded main to develop 35de964b1e - 3 filing commit(s), no hand-in (no gate, no tick)";
    line(
        c,
        "owed",
        &json!({"batch": "lane-133", "info": true, "line": ff}),
    );
    let (got, sleeps) = run(c, false, &|n| {
        if n == 3 {
            owed(
                c,
                "lane: batch lane-134 red at attempt 1 - ONE fix-up builder is owed",
            );
        }
    });
    assert_eq!(
        got.unwrap(),
        [
            "lane: meanwhile, owing nothing: batch lane-130 landed - 468 T126 (1 change(s), 2 run(s), 3.5 minutes); batch lane-133 fast-forwarded main to develop 35de964b1e - 3 filing commit(s), no hand-in (no gate, no tick)",
            "lane: batch lane-134 red at attempt 1 - ONE fix-up builder is owed",
        ]
    );
    assert_eq!(sleeps, 3);
    // every line was taken: the next wait blocks for the next owed line
    let (got, _) = run(c, false, &|n| {
        if n == 2 {
            owed(c, "lane: next");
        }
    });
    assert_eq!(got.unwrap(), ["lane: next"]);
}

// With nothing informational past the mark the owed lines are printed as ever, with no summary line.
#[test]
fn owed_lines_alone_have_no_summary() {
    let t = told::dir("lane-wake-info-none");
    owed(t.path(), "lane: one");
    let (got, sleeps) = run(t.path(), false, &nothing);
    assert_eq!(got.unwrap(), ["lane: one"]);
    assert_eq!(sleeps, 0);
}

// A wait over a repository whose `staging` stands untaken by `develop` past two of the heartbeat's periods, with one line of
// `event` on the lane's log a minute before the wait begins and no later line: the heartbeat lines written to the log, and the
// wait's lines.
fn heartbeat_after(event: &str, name: &str) -> (Vec<serde_json::Value>, Vec<String>) {
    let scratch = told::dir(name);
    let repo = scratch.path();
    git(repo, &["init", "-q"]);
    git(repo, &["commit", "-q", "--allow-empty", "-m", "main"]);
    let main = git(repo, &["rev-parse", "HEAD"]);
    git(repo, &["update-ref", "refs/remotes/origin/main", &main]);
    git(repo, &["update-ref", "refs/heads/develop", &main]);
    git(repo, &["commit", "-q", "--allow-empty", "-m", "validated"]);
    let tip = git(repo, &["rev-parse", "HEAD"]);
    git(repo, &["update-ref", "refs/heads/staging", &tip]);
    let at: f64 = git(repo, &["log", "-1", "--format=%ct", &main])
        .parse()
        .unwrap();
    let common = repo.join(".git");
    let start = at + 2.0 * HEARTBEAT_S + 10.0;
    #[allow(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a commit's time, positive and far inside u64"
    )]
    let (year, month, day, hour, minute, second) = l7r_base::log::civil((start - 60.0) as u64);
    let utc = format!("{year:04}-{month:02}-{day:02}T{hour:02}:{minute:02}:{second:02}Z");
    log::append(&common, &utc, event, &json!({"tip": "x"})).unwrap();
    let clock = Cell::new(start);
    let sleeps = Cell::new(0);
    let now = || clock.get();
    let sleep = |secs: f64| {
        clock.set(clock.get() + secs);
        sleeps.set(sleeps.get() + 1);
        tick(sleeps.get());
    };
    let alive = || false;
    let wait_on = Wait {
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
        waiting: None,
        offer: None,
        drained: None,
        promotion: None,
        quiet: None,
    };
    let got = wait(&wait_on).unwrap();
    let beats = log::read(&common)
        .to_vec()
        .into_iter()
        .filter(|l| l["why"] == "heartbeat")
        .collect();
    (beats, got)
}

// `staging` untaken past the heartbeat's ceiling while the lane's batches still move (a line of the runner's own within
// `LANE_STALL_S`, here a take of main) is written `info` and wakes nothing, since the lane is working. Once the log has been
// silent past that bound, the next ceiling's heartbeat wakes the wait, the first summed up before it.
// Asserts COORDINATOR_KEPT_AWAKE.woken_only_to_act.
#[test]
fn a_heartbeat_while_the_lane_s_log_moves_wakes_nothing() {
    let (beats, got) = heartbeat_after("take-main", "lane-wake-info-heartbeat");
    assert_eq!(beats.len(), 2, "{beats:?}");
    assert_eq!(beats[0]["info"], true, "{beats:?}");
    assert!(beats[1].get("info").is_none(), "{beats:?}");
    assert_eq!(got.len(), 2, "{got:?}");
    assert!(
        got[0].starts_with("lane: meanwhile, owing nothing: work has waited"),
        "{got:?}"
    );
    assert!(got[1].contains("has waited 180 minutes"), "{got:?}");
}

// A line of the lane's log that is no batch's, such as the `backup-push` of every filing or the `knob` of `make tiers`, is no
// move: the heartbeat over it wakes the wait at the first ceiling. Counted as a move, such lines would hide a lane at a
// standstill.
// Asserts COORDINATOR_KEPT_AWAKE.woken_only_to_act.
#[test]
fn a_heartbeat_over_lines_that_are_no_batch_s_still_wakes() {
    for event in ["backup-push", "knob", "tree-held", "hold", "release"] {
        let (beats, got) = heartbeat_after(event, "lane-wake-info-not-moving");
        assert_eq!(beats.len(), 1, "{event}: {beats:?}");
        assert!(beats[0].get("info").is_none(), "{event}: {beats:?}");
        assert_eq!(got.len(), 1, "{event}: {got:?}");
        assert!(
            got[0].contains("has waited 120 minutes"),
            "{event}: {got:?}"
        );
    }
}

// An owing line past the mark that the wait cannot take does not end the wait with nothing to say. Another reader holds the
// mark's lock (here its path is a directory, which no reader can open); the wait goes on and takes the line once the lock is
// free.
#[test]
fn an_owing_line_another_reader_holds_is_waited_for() {
    let tmp = told::dir("lane-wake-info-locked");
    let common = tmp.path();
    owed(common, "lane: one");
    let lock = l7r_base::names::lane_dir(common).join(l7r_lane::lane_wake::MARK_LOCK);
    std::fs::create_dir_all(&lock).unwrap();
    let (got, sleeps) = run(common, false, &|n| {
        if n == 2 {
            std::fs::remove_dir(&lock).unwrap();
        }
    });
    assert_eq!(got.unwrap(), ["lane: one"]);
    assert_eq!(sleeps, 2);
}
