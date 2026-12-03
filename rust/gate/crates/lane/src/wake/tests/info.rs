//! THE WAKES THAT OWE NOTHING (468 T129; the GM 2026-12-03: "That is sooooooo much output and so many turns!"): an `owed` line
//! written `info` - a batch landed, main fast-forwarded, a heartbeat while the lane's log still moves - ends no wait; it stays past
//! the mark and rides, summed up in one line, with the next line that owes the session an action.

use std::cell::Cell;

use l7r_shared::lane_wake::heartbeat::HEARTBEAT_S;
use l7r_shared::tempdir::TempDir;
use serde_json::json;

use super::super::{wait, Wait, FIXUP_STALL_S, SETTLE_S, STALL_S};
use super::{git, line, nothing, owed, run, tick, HOLD_S};
use crate::log;

/// RED FIRST: a landed batch's line, written `info`, wakes nothing; the next owed line wakes the wait, the landed one summed up
/// before it.
#[test]
fn an_informational_line_wakes_nothing_and_rides_with_the_next_owed_line() {
    let t = TempDir::new("lane-wake-info");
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

/// With nothing informational past the mark the owed lines are printed as ever, with no summary line.
#[test]
fn owed_lines_alone_have_no_summary() {
    let t = TempDir::new("lane-wake-info-none");
    owed(t.path(), "lane: one");
    let (got, sleeps) = run(t.path(), false, &nothing);
    assert_eq!(got.unwrap(), ["lane: one"]);
    assert_eq!(sleeps, 0);
}

/// RED FIRST: `origin/main` past the heartbeat's ceiling while the lane's log still moves (a line that is no `owed` one within
/// `LANE_STALL_S`) is written `info` and wakes nothing - the lane is working, not stalled; once the log falls silent past that bound
/// the next ceiling's heartbeat wakes the wait as ever.
#[test]
fn a_heartbeat_while_the_lane_s_log_moves_wakes_nothing() {
    let t = TempDir::new("lane-wake-info-heartbeat");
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
    let start = at + 2.0 * HEARTBEAT_S + 10.0;
    // the lane wrote a line a minute before the wait began: it moves
    #[allow(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a commit's time, positive and far inside u64"
    )]
    let (y, mo, d, h, mi, s) = l7r_shared::log::civil((start - 60.0) as u64);
    let utc = format!("{y:04}-{mo:02}-{d:02}T{h:02}:{mi:02}:{s:02}Z");
    log::append(&common, &utc, "take-main", &json!({"tip": "x"})).unwrap();
    let clock = Cell::new(start);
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
    };
    // this ceiling's heartbeat is written `info`; the log then silent, the next ceiling's wakes - the first summed up before it
    let got = wait(&w).unwrap();
    let lane = log::read(&common);
    let beats: Vec<&serde_json::Value> = lane.iter().filter(|l| l["why"] == "heartbeat").collect();
    assert_eq!(beats.len(), 2, "{beats:?}");
    assert_eq!(beats[0]["info"], true, "{beats:?}");
    assert!(beats[1].get("info").is_none(), "{beats:?}");
    assert_eq!(got.len(), 2, "{got:?}");
    assert!(
        got[0].starts_with("lane: meanwhile, owing nothing: origin/main"),
        "{got:?}"
    );
    assert!(got[1].contains("has not moved for 180 minutes"), "{got:?}");
    assert!(sleeps.get() > 0);
}
