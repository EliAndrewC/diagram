//! The coordinator's heartbeat (464 T160): main unmoved past the ceiling while the lane has work stands as a stall naming what it
//! waits on, said once a ceiling; main moved within it, no `origin/main`, or a lane with no work, is quiet.

use std::path::Path;
use std::process::Command;

use serde_json::json;

use super::{quiet, stall, standing, Quiet, WHY};
use crate::tempdir::TempDir;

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

/// A repository whose `origin/main` is its first commit, moved at the test's own time; `ahead` commits on `develop` past it.
/// Returns main's tip and when it moved (its committer time, seconds).
fn repo(t: &TempDir, ahead: usize) -> (String, f64) {
    git(t.path(), &["init", "-q"]);
    git(t.path(), &["commit", "-q", "--allow-empty", "-m", "main"]);
    let main = git(t.path(), &["rev-parse", "HEAD"]);
    git(t.path(), &["update-ref", "refs/remotes/origin/main", &main]);
    for n in 0..ahead {
        git(
            t.path(),
            &["commit", "-q", "--allow-empty", "-m", &format!("f{n}")],
        );
    }
    let tip = git(t.path(), &["rev-parse", "HEAD"]);
    git(t.path(), &["update-ref", "refs/heads/develop", &tip]);
    let at: f64 = git(t.path(), &["log", "-1", "--format=%ct", &main])
        .parse()
        .unwrap();
    (main, at)
}

fn lane(common: &Path, lines: &[serde_json::Value]) {
    std::fs::create_dir_all(super::super::dir(common)).unwrap();
    let text: String = lines.iter().map(|l| l.to_string() + "\n").collect();
    std::fs::write(super::super::dir(common).join(super::super::FILE), text).unwrap();
}

#[test]
fn main_unmoved_past_the_ceiling_with_develop_ahead_stands_naming_what_it_waits_on() {
    let t = TempDir::new("heartbeat-ahead");
    let (main, at) = repo(&t, 2);
    // within the ceiling: quiet
    assert_eq!(quiet(t.path(), at + 3599.0, 3600.0), None);
    // past it: the first ceiling, then the third
    let q = quiet(t.path(), at + 3600.0 + 5.0, 3600.0).unwrap();
    assert_eq!((q.main.as_str(), q.period), (main.as_str(), 1));
    assert_eq!(
        quiet(t.path(), at + 3.0 * 3600.0 + 1.0, 3600.0)
            .unwrap()
            .period,
        3
    );
    let s = stall(t.path(), at + 7300.0, 3600.0).unwrap();
    assert_eq!(
        s.waits_on,
        vec![
            "develop 2 commit(s) ahead of origin/main".to_owned(),
            "the runner is not running".to_owned()
        ]
    );
    let line = s.line();
    assert!(
        line.starts_with(&format!(
            "lane: origin/main ({}) has not moved for 122 minutes",
            &main[..10]
        )),
        "{line}"
    );
    assert!(
        line.contains("develop 2 commit(s) ahead of origin/main; the runner is not running"),
        "{line}"
    );
    // its owed line's key, said once a ceiling
    let f = s.fields();
    assert_eq!(
        (f["why"].as_str(), f["period"].as_u64()),
        (Some(WHY), Some(2))
    );
    let owed = json!({"event": "owed", "why": WHY, "main": main, "period": 2, "line": line});
    assert!(s.quiet.said(&[owed.clone()]));
    let next = Quiet {
        period: 3,
        ..s.quiet.clone()
    };
    assert!(!next.said(&[owed]));
}

#[test]
fn an_open_batch_awaiting_its_fix_up_stands_with_main_level_and_an_idle_lane_does_not() {
    let t = TempDir::new("heartbeat-batch");
    let (_main, at) = repo(&t, 0);
    // nothing ahead, no batch, no hand-in: an idle lane's main may stand for days
    assert_eq!(stall(t.path(), at + 86_400.0, 3600.0), None);
    let batch = json!({"event": "batch", "batch": "lane-43", "changes": ["abcdef1"]});
    let fixup = json!({"event": "fixup", "batch": "lane-43", "repair": "r80"});
    lane(t.path(), &[batch, fixup]);
    let q = quiet(t.path(), at + 7200.0, 3600.0).unwrap();
    let s = standing(t.path(), q, at + 7200.0).unwrap();
    assert_eq!(
        s.waits_on[0],
        "batch lane-43 awaiting its fix-up, repair r80"
    );
}

#[test]
fn no_origin_main_says_nothing() {
    let t = TempDir::new("heartbeat-none");
    assert_eq!(quiet(t.path(), 1e12, 3600.0), None);
    git(t.path(), &["init", "-q"]);
    assert_eq!(quiet(t.path(), 1e12, 3600.0), None);
}
