// The lane drained: idle over `origin/main` only with nothing held, open, waiting, ahead or offered, and said once for each main
// that the lane was not idle over as the wait started.

use std::path::{Path, PathBuf};
use std::process::Command;

use l7r_base::builder_pool::{self, Tree};
use l7r_base::tempdir::TempDir;
use serde_json::json;

use super::{idle, Seen};
use crate::log;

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

// A repository whose `origin/main`, `staging` and `develop` stand at one commit: its git common directory and that commit.
fn landed(t: &TempDir) -> (PathBuf, String) {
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
    (t.path().join(".git"), main)
}

fn nothing() -> Vec<String> {
    Vec::new()
}

#[test]
fn a_landed_lane_with_nothing_offered_is_idle_over_main() {
    let t = TempDir::new("lane-drained-idle");
    let (c, main) = landed(&t);
    assert_eq!(idle(&c, &nothing), Some(main));
    // a branch that does not exist has nothing to land
    git(t.path(), &["update-ref", "-d", "refs/heads/staging"]);
    assert!(idle(&c, &nothing).is_some());
}

#[test]
fn a_branch_ahead_of_main_is_no_idle() {
    let t = TempDir::new("lane-drained-ahead");
    let (c, _) = landed(&t);
    git(t.path(), &["commit", "-q", "--allow-empty", "-m", "filing"]);
    let tip = git(t.path(), &["rev-parse", "HEAD"]);
    git(t.path(), &["update-ref", "refs/heads/develop", &tip]);
    assert_eq!(idle(&c, &nothing), None);
}

#[test]
fn a_pick_offered_is_no_idle() {
    let t = TempDir::new("lane-drained-pick");
    let (c, _) = landed(&t);
    assert_eq!(idle(&c, &|| vec!["468 T1".to_owned()]), None);
}

#[test]
fn a_builder_in_flight_or_a_batch_open_is_no_idle() {
    let t = TempDir::new("lane-drained-held");
    let (c, _) = landed(&t);
    log::append(
        &c,
        "2026-12-06T08:00:00Z",
        "batch",
        &json!({"batch": "lane-1", "changes": ["a1b2c3d4e5"]}),
    )
    .unwrap();
    assert_eq!(idle(&c, &nothing), None);
    log::append(
        &c,
        "2026-12-06T08:10:00Z",
        "landed",
        &json!({"batch": "lane-1", "landed": ["a1b2c3d4e5"]}),
    )
    .unwrap();
    assert!(idle(&c, &nothing).is_some());
    let held = Tree {
        tree: t.path().join("b1"),
        feature: "468".to_owned(),
        tasks: vec!["T1".to_owned()],
        since: "2026-12-06T08:00:00Z".to_owned(),
    };
    builder_pool::write(&c, &[held]).unwrap();
    assert_eq!(idle(&c, &nothing), None);
}

#[test]
fn a_hand_in_waiting_is_no_idle() {
    let t = TempDir::new("lane-drained-waiting");
    let (c, _) = landed(&t);
    git(
        t.path(),
        &["commit", "-q", "--allow-empty", "-m", "468 T1: one"],
    );
    let sha = git(t.path(), &["rev-parse", "HEAD"]);
    git(t.path(), &["update-ref", "refs/heads/task/468-T1", &sha]);
    let done = json!({"event": "done", "handed_in": true, "detail": "468 T1", "commit": sha, "utc": "2026-12-06T08:00:00Z"});
    std::fs::write(c.join("builder-pool.log"), format!("{done}\n")).unwrap();
    assert_eq!(idle(&c, &nothing), None);
}

#[test]
fn no_origin_main_is_no_idle() {
    let t = TempDir::new("lane-drained-no-main");
    git(t.path(), &["init", "-q"]);
    assert_eq!(idle(&t.path().join(".git"), &nothing), None);
}

#[test]
fn the_drain_is_said_once_a_main_the_wait_did_not_start_idle_over() {
    let main = "cccccccccccccccccccccccccccccccccccccccc".to_owned();
    let at_main = || Some(main.clone());
    let busy = || None;
    // idle over the same main as the wait started: the session has seen it
    let seen = Seen::start(Some(&at_main));
    assert_eq!(seen.poll(&at_main), None);
    assert_eq!(seen.poll(&busy), None);
    // not idle as it started, idle now
    let seen = Seen::start(Some(&busy));
    let said = seen.poll(&at_main).unwrap();
    assert!(said.contains("origin/main (cccccccccc)"), "{said}");
    // no seam at the start reads as not idle
    assert!(Seen::start(None).poll(&at_main).is_some());
}
