// The heartbeat's stall measures the lane's work reaching `develop` - `staging` ahead of it untaken, a batch open, a hand-in
// `develop` lacks - and never `origin/main` standing still behind a `develop` ahead of it, which is a report line, no stall.

use std::path::Path;
use std::process::Command;

use serde_json::json;

use super::super::stall;
use l7r_base::tempdir::TempDir;

// `git -C repo <args>`, its committer and author time `at` (epoch seconds) where given; its trimmed stdout.
fn git_at(repo: &Path, at: Option<f64>, args: &[&str]) -> String {
    // the repository is held in memory (`testkit::git`)
    if args.first() == Some(&"init") {
        assert!(l7r_base::testkit::git::run(&repo.to_string_lossy(), args).ok());
        return String::new();
    }
    let mut cmd = Command::new("git");
    cmd.arg("-C")
        .arg(repo)
        .args(["-c", "user.name=t", "-c", "user.email=t@t"])
        .args(args);
    if let Some(at) = at {
        let date = format!("@{at:.0} +0000");
        cmd.env("GIT_COMMITTER_DATE", &date)
            .env("GIT_AUTHOR_DATE", &date);
    }
    let out = l7r_base::spawn::output(&mut cmd).unwrap();
    String::from_utf8_lossy(&out.stdout).trim().to_owned()
}

// An empty commit `msg` made at `at` on HEAD; its sha.
fn commit(repo: &Path, at: f64, msg: &str) -> String {
    git_at(
        repo,
        Some(at),
        &["commit", "-q", "--allow-empty", "-m", msg],
    );
    git_at(repo, None, &["rev-parse", "HEAD"])
}

fn set(repo: &Path, r: &str, sha: &str) {
    git_at(repo, None, &["update-ref", r, sha]);
}

const AT: f64 = 1_800_000_000.0;

// Asserts COORDINATOR_KEPT_AWAKE.lane_wait_running.
#[test]
fn main_unmoved_behind_a_develop_ahead_of_it_is_no_stall() {
    let t = TempDir::new("heartbeat-develop-main");
    git_at(t.path(), None, &["init", "-q"]);
    let main = commit(t.path(), AT, "main");
    set(t.path(), "refs/remotes/origin/main", &main);
    commit(t.path(), AT + 60.0, "promoted 1");
    let tip = commit(t.path(), AT + 120.0, "promoted 2");
    set(t.path(), "refs/heads/develop", &tip);
    set(t.path(), "refs/heads/staging", &tip);
    // three hours on: main has not moved, develop stands 2 ahead of it, and nothing waits to reach develop
    assert_eq!(stall(t.path(), AT + 3.0 * 3600.0, 3600.0), None);
    // said as a report line instead
    let report = super::super::main_report(t.path(), AT + 3.0 * 3600.0 + 30.0);
    assert_eq!(
        report.as_deref(),
        Some(format!("main: origin/main ({}) has not moved for 180 minutes, develop 2 commit(s) ahead of it - a report, no stall: work need only reach develop (477 T744)", &main[..10]).as_str())
    );
    // develop level with main: nothing to report
    set(t.path(), "refs/heads/develop", &main);
    assert_eq!(super::super::main_report(t.path(), AT + 3.0 * 3600.0), None);
}

// Asserts COORDINATOR_KEPT_AWAKE.lane_wait_running.
#[test]
fn staging_ahead_of_develop_untaken_past_the_ceiling_stands_though_a_filing_moved_develop() {
    let t = TempDir::new("heartbeat-develop-staging");
    git_at(t.path(), None, &["init", "-q"]);
    let base = commit(t.path(), AT, "base");
    set(t.path(), "refs/remotes/origin/main", &base);
    // a change validated onto staging at AT + 600, never promoted
    let change = commit(t.path(), AT + 600.0, "hand-in");
    set(t.path(), "refs/heads/staging", &change);
    // develop moved by a spec-only filing five minutes before `now`
    git_at(t.path(), None, &["checkout", "-q", "--detach", &base]);
    let now = AT + 600.0 + 70.0 * 60.0;
    let filing = commit(t.path(), now - 300.0, "filing");
    set(t.path(), "refs/heads/develop", &filing);
    let s = stall(t.path(), now, 3600.0).unwrap();
    assert_eq!(s.waits_on[0], "staging 1 commit(s) ahead of develop");
    assert_eq!(s.fields()["since"].as_f64(), Some(AT + 600.0));
    let line = s.line();
    assert!(line.contains("waited 70 minutes"), "{line}");
    assert!(!line.contains("origin/main"), "{line}");
}

// Asserts COORDINATOR_KEPT_AWAKE.lane_wait_running.
#[test]
fn a_hand_in_develop_holds_is_no_work_though_main_lacks_it() {
    let t = TempDir::new("heartbeat-develop-hand-in");
    git_at(t.path(), None, &["init", "-q"]);
    let main = commit(t.path(), AT, "main");
    set(t.path(), "refs/remotes/origin/main", &main);
    let tip = commit(t.path(), AT + 60.0, "468 T1");
    set(t.path(), "refs/heads/develop", &tip);
    set(t.path(), "refs/heads/staging", &tip);
    set(t.path(), "refs/l7r/done/468-T1", &tip);
    let done = json!({"event": "done", "handed_in": true, "detail": "468 T1", "commit": tip, "utc": "2027-01-15T08:00:00Z"});
    std::fs::write(
        t.path().join(l7r_base::names::POOL_LOG),
        done.to_string() + "\n",
    )
    .unwrap();
    assert_eq!(stall(t.path(), AT + 5.0 * 3600.0, 3600.0), None);
}
