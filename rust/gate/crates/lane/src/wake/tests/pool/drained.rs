//! RED FIRST (468 T275): on 2026-12-06 lane-228, lane-229 and lane-230 landed by 08:55Z, both queues emptied with no builder in
//! flight and no pick, and the coordinator's `make lane-wait` (started 08:20Z) was still waiting at 13:19Z - 4.4 hours with nothing
//! owed, so the session never woke to report or move on. These tests run a drained lane on a scratch repository and the wait's own
//! clock.

use std::cell::Cell;
use std::path::{Path, PathBuf};
use std::process::Command;

use l7r_shared::lane_wake::heartbeat::HEARTBEAT_S;
use l7r_shared::tempdir::TempDir;
use serde_json::json;

use super::super::super::offer::{Offer, GRACE_S};
use super::super::super::{wait, Wait, FIXUP_STALL_S, SETTLE_S, STALL_S};
use super::super::{line, tick, HOLD_S};

fn git(repo: &Path, args: &[&str]) -> String {
    let out = Command::new("git")
        .arg("-C")
        .arg(repo)
        .args(["-c", "user.name=t", "-c", "user.email=t@t"])
        .args(args)
        .output()
        .unwrap();
    String::from_utf8_lossy(&out.stdout).trim().to_owned()
}

/// A repository whose `origin/main`, `staging` and `develop` stand at one commit: its git common directory.
fn landed_repo(t: &TempDir) -> PathBuf {
    git(t.path(), &["init", "-q"]);
    git(t.path(), &["commit", "-q", "--allow-empty", "-m", "main"]);
    let main = git(t.path(), &["rev-parse", "HEAD"]);
    for r in [
        "refs/remotes/origin/main",
        "refs/heads/staging",
        "refs/heads/develop",
    ] {
        git(t.path(), &["update-ref", r, &main]);
    }
    t.path().join(".git")
}

/// One more commit on `staging`, ahead of `origin/main`.
fn staging_ahead(repo: &Path) {
    git(repo, &["commit", "-q", "--allow-empty", "-m", "hand-in"]);
    let tip = git(repo, &["rev-parse", "HEAD"]);
    git(repo, &["update-ref", "refs/heads/staging", &tip]);
}

/// `origin/main` brought to `staging`'s tip, as a landing does.
fn land(repo: &Path) {
    let tip = git(repo, &["rev-parse", "refs/heads/staging"]);
    git(repo, &["update-ref", "refs/heads/develop", &tip]);
    git(repo, &["update-ref", "refs/remotes/origin/main", &tip]);
}

/// A wait on `common` whose clock starts at 1000 s and moves 5 s a sleep, the runner dead, nothing offered, the lane's idle read
/// from `common` itself; `at_sleep` run at each sleep. The lines it returned and the sleeps it took.
fn run(common: &Path, at_sleep: &dyn Fn(usize)) -> (Vec<String>, usize) {
    let clock = Cell::new(1000.0);
    let sleeps = Cell::new(0);
    let now = || clock.get();
    let sleep = |s: f64| {
        clock.set(clock.get() + s);
        sleeps.set(sleeps.get() + 1);
        tick(sleeps.get());
        at_sleep(sleeps.get());
    };
    let alive = || false;
    let pick = Vec::<String>::new;
    let idle = || super::super::super::drained::idle(common, &pick);
    let w = Wait {
        common,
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
        pool_idle: Some(&|| true),
        offer: Some(Offer {
            pick: &pick,
            grace_s: GRACE_S,
        }),
        drained: Some(&idle),
        promotion: None,
        quiet: None,
    };
    (wait(&w).unwrap(), sleeps.get())
}

/// The incident: staging ahead of main as the wait starts (work in the lane), then the batch lands and the lane drains - the wait
/// returns at once, the landed line summed up before its one line.
#[test]
fn a_lane_that_drains_while_the_wait_runs_wakes_it_once() {
    let t = TempDir::new("lane-wake-drained");
    let c = landed_repo(&t);
    staging_ahead(t.path());
    let (lines, sleeps) = run(&c, &|n| {
        if n == 10 {
            land(t.path());
            let said = "lane: batch lane-230 landed - 468 T1 (1 change(s), 1 run(s), 3.0 minutes)";
            line(
                &c,
                "owed",
                &json!({"batch": "lane-230", "info": true, "line": said}),
            );
        }
    });
    assert_eq!(sleeps, 10, "{lines:?}");
    assert!(
        lines[0].starts_with("lane: meanwhile, owing nothing: batch lane-230 landed"),
        "{lines:?}"
    );
    assert!(lines[1].starts_with("lane: the lane is idle"), "{lines:?}");
    assert_eq!(lines.len(), 2, "{lines:?}");
}
