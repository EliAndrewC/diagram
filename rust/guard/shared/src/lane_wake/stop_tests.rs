//! The pool-idle Stop's lane and hold rules read the lane's log and the pool's log ONCE a Stop (470 T141): the owed dispatch, the
//! heartbeat's stall, what the lane holds and the standing hold each asked of one reading, where each parsed both logs again.

use std::path::Path;
use std::process::Command;

use serde_json::json;

use crate::lane_log::PARSED;
use crate::tempdir::TempDir;

fn git(repo: &Path, args: &[&str]) -> String {
    let who = ["-c", "user.name=t", "-c", "user.email=t@t"];
    let out =
        crate::spawn::output(Command::new("git").arg("-C").arg(repo).args(who).args(args)).unwrap();
    String::from_utf8_lossy(&out.stdout).trim().to_owned()
}

/// The parses of the file named `name` on this thread since the last [`clear`].
fn parsed(name: &str) -> usize {
    PARSED.with_borrow(|p| {
        p.iter()
            .filter(|f| f.file_name().is_some_and(|n| n == name))
            .count()
    })
}

fn clear() {
    PARSED.with_borrow_mut(Vec::clear);
}

/// A checkout of the develop branch layout (476 T08), its registry naming the coordinator's tree, whose `origin/main` stood still past the ceiling with `develop` ahead, an open batch, a hand-in on the pool's log
/// and a standing hold: every reading of the Stop's lane and hold rules runs. Returns the common directory and the Stop's time.
fn world(t: &TempDir) -> (std::path::PathBuf, f64) {
    git(t.path(), &["init", "-q"]);
    git(t.path(), &["commit", "-q", "--allow-empty", "-m", "main"]);
    let main = git(t.path(), &["rev-parse", "HEAD"]);
    git(t.path(), &["update-ref", "refs/remotes/origin/main", &main]);
    git(t.path(), &["commit", "-q", "--allow-empty", "-m", "work"]);
    let tip = git(t.path(), &["rev-parse", "HEAD"]);
    git(t.path(), &["update-ref", "refs/heads/develop", &tip]);
    git(t.path(), &["update-ref", "refs/l7r/done/461-T12", &tip]);
    let at: f64 = git(t.path(), &["log", "-1", "--format=%ct", &main])
        .parse()
        .unwrap();
    let common = t.path().join(".git");
    // GUARD_EDIT_OK: feature 476 T08 - step 11 unit R-G6: the checkout of the develop branch layout, its registry naming the coordinator's tree
    let coordinator = crate::builder_pool::Tree {
        tree: t.path().join(".worktrees/coordinator"),
        feature: String::new(),
        tasks: vec![crate::builder_pool::COORDINATOR.to_owned()],
        since: String::new(),
    };
    crate::builder_pool::write(&common, &[coordinator]).unwrap();
    std::fs::create_dir_all(super::dir(&common)).unwrap();
    let batch = json!({"event": "batch", "batch": "461-1", "changes": ["abcdef1"]});
    std::fs::write(
        super::dir(&common).join(super::FILE),
        batch.to_string() + "\n",
    )
    .unwrap();
    let done = json!({"event": "done", "handed_in": true, "detail": "461 T12", "commit": tip, "utc": "2026-11-28T01:00:00Z"});
    std::fs::write(common.join(super::POOL_LOG), done.to_string() + "\n").unwrap();
    let hold = crate::lane_hold::Hold {
        utc: "2026-11-28T01:00:00Z".to_owned(),
        reason: "a test".to_owned(),
        who: "t".to_owned(),
    };
    crate::lane_hold::write(&common, &hold).unwrap();
    (common, at + 7300.0)
}

#[test]
fn a_stop_parses_the_lane_log_and_the_pool_log_once() {
    let t = TempDir::new("lane-stop-reads");
    let (common, now) = world(&t);
    clear();
    // the lane rule's readings, in judge_lane's order, then the hold rule's, all of one reading (pool-idle-hooks' `decide`)
    let r = super::Reading::new(common.clone());
    let owed = super::owed::dispatch_owed_in(&r);
    let stall = super::heartbeat::stall_in(&r, now, 3600.0).unwrap();
    stall.record_shown_in(&r, now).unwrap();
    let holds = super::holds_in(&r);
    let hold = crate::lane_hold::standing_in(&r, now).unwrap();
    assert_eq!(owed, None);
    assert_eq!(holds.as_deref(), Some("batch 461-1 is open"));
    assert_eq!(hold.waiting, 1);
    assert!(stall.waits_on.iter().any(|w| w.starts_with("batch 461-1")));
    assert_eq!((parsed(super::FILE), parsed(super::POOL_LOG)), (1, 1));
}
