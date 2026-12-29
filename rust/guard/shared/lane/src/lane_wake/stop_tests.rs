// The pool-idle Stop's lane and hold rules parse the lane's log and the pool's log at most once a Stop: the owed dispatch, the
// heartbeat's stall, what the lane holds and the standing hold are each asked of one reading.

use std::fmt::Write as _;
use std::path::Path;
use std::process::Command;

use serde_json::json;

use crate::lane_log::PARSED;
use karo_os::tempdir::TempDir;

// `git -C <repo> <args>`'s trimmed stdout, the repository held in memory (`testkit::git`).
fn git(repo: &Path, args: &[&str]) -> String {
    if args.first() == Some(&"init") {
        assert!(karo_os::testkit::git::run(&repo.to_string_lossy(), args).ok());
        return String::new();
    }
    let who = ["-c", "user.name=t", "-c", "user.email=t@t"];
    let out = karo_os::spawn::output(Command::new("git").arg("-C").arg(repo).args(who).args(args))
        .unwrap();
    String::from_utf8_lossy(&out.stdout).trim().to_owned()
}

// The parses of the file named `name` on this thread since the last [`clear`].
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

// A checkout of the develop branch layout, its registry naming the coordinator's tree, whose `origin/main` stood still past the
// ceiling with `develop` ahead, an open batch, a hand-in on the pool's log and a standing hold: every reading of the Stop's lane
// and hold rules runs. Returns the common directory and the Stop's time.
fn world(t: &TempDir) -> (std::path::PathBuf, f64) {
    git(t.path(), &["init", "-q"]);
    git(t.path(), &["commit", "-q", "--allow-empty", "-m", "main"]);
    let main = git(t.path(), &["rev-parse", "HEAD"]);
    git(t.path(), &["update-ref", "refs/remotes/origin/main", &main]);
    git(t.path(), &["commit", "-q", "--allow-empty", "-m", "work"]);
    let tip = git(t.path(), &["rev-parse", "HEAD"]);
    git(t.path(), &["update-ref", "refs/heads/develop", &tip]);
    git(t.path(), &["update-ref", "refs/karo/done/461-T12", &tip]);
    let at: f64 = git(t.path(), &["log", "-1", "--format=%ct", &main])
        .parse()
        .unwrap();
    let common = t.path().join(".git");
    let coordinator = karo_text::builder_pool::Tree {
        tree: t.path().join(".worktrees/coordinator"),
        feature: String::new(),
        tasks: vec![karo_text::builder_pool::COORDINATOR.to_owned()],
        since: String::new(),
    };
    karo_text::builder_pool::write(&common, &[coordinator]).unwrap();
    std::fs::create_dir_all(karo_text::names::lane_dir(&common)).unwrap();
    let batch = json!({"event": "batch", "batch": "461-1", "changes": ["abcdef1"]});
    std::fs::write(
        karo_text::names::lane_dir(&common).join(karo_text::names::LANE_LOG),
        batch.to_string() + "\n",
    )
    .unwrap();
    let done = json!({"event": "done", "handed_in": true, "detail": "461 T12", "commit": tip, "utc": "2026-11-28T01:00:00Z"});
    std::fs::write(common.join(super::POOL_LOG), done.to_string() + "\n").unwrap();
    let hold = crate::lane_hold::Hold {
        utc: "2026-11-28T01:00:00Z".to_owned(),
        reason: "a test".to_owned(),
        who: "t".to_owned(),
        wind_down: false,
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
    assert_eq!(hold.waiting(), 1);
    assert!(stall.waits_on.iter().any(|w| w.starts_with("batch 461-1")));
    assert_eq!(
        (parsed(karo_text::names::LANE_LOG), parsed(super::POOL_LOG)),
        (1, 0)
    );
}

// A Stop under a hold already reminded of, and past its stale bound, asks the hold and the owed dispatch and parses neither log whole:
// a count of the waiting hand-ins made for a line it does not say would parse both. A line that is said counts them.
#[test]
fn a_stop_under_a_hold_that_says_no_line_counts_nothing() {
    let t = TempDir::new("lane-stop-held");
    let (common, now) = world(&t);
    let first = super::Reading::new(common.clone());
    let hold = crate::lane_hold::standing_in(&first, now).unwrap();
    let remind = |s: &crate::lane_hold::Standing| {
        let due = || crate::deliberate::due(s, f64::MAX, Some(0.0));
        crate::deliberate::remind_once(&common, t.path(), s, due)
    };
    let said = remind(&hold).unwrap();
    assert!(said.contains("1 hand-in(s) waiting"), "{said}");
    crate::lane_log::FORMED.set(0);
    let r = super::Reading::new(common.clone());
    let hold = crate::lane_hold::standing_in(&r, now).unwrap();
    assert_eq!(remind(&hold), None);
    assert!(!super::owed::may_owe(&common));
    assert_eq!(crate::lane_log::FORMED.get(), 0);
}

// The waiting hand-ins are assembled over the reading's own batches, not formed again.
#[test]
fn a_stop_forms_the_lane_batches_once() {
    let t = TempDir::new("lane-stop-forms");
    let (common, now) = world(&t);
    crate::lane_log::FORMED.set(0);
    let r = super::Reading::new(common);
    let _ = super::heartbeat::stall_in(&r, now, 3600.0).unwrap();
    let _ = super::holds_in(&r);
    assert_eq!(r.waiting().len(), 1);
    assert_eq!(crate::lane_log::FORMED.get(), 1);
}

// A reading whose whole logs no rule asked for parses only the lines its readers can read - `run` and `knob` lines in the lane's
// log and `lane` lines in the pool's are read by none - and its rules answer as one whose logs were asked for first.
#[test]
fn a_stop_parses_only_the_lines_its_rules_read() {
    let t = TempDir::new("lane-stop-lines");
    let (common, now) = world(&t);
    let lane = karo_text::names::lane_dir(&common).join(karo_text::names::LANE_LOG);
    let pool = common.join(super::POOL_LOG);
    let mut text = std::fs::read_to_string(&lane).unwrap();
    for i in 0..50 {
        let _ = writeln!(
            text,
            "{}\n{}",
            json!({"event": "run", "tier": "check", "code": 0, "seconds": i}),
            json!({"event": "knob", "name": "x", "value": i})
        );
    }
    std::fs::write(&lane, text).unwrap();
    let mut text = std::fs::read_to_string(&pool).unwrap();
    for i in 0..50 {
        let _ = writeln!(
            text,
            "{}",
            json!({"event": "lane", "tree": "/t", "detail": i})
        );
    }
    std::fs::write(&pool, text).unwrap();
    let answers = |r: &super::Reading| {
        let stall = super::heartbeat::stall_in(r, now, 3600.0).unwrap();
        (stall.waits_on, super::holds_in(r), r.waiting().to_vec())
    };
    let whole = super::Reading::new(common.clone());
    let _ = whole.logs();
    let rules = super::Reading::new(common);
    assert_eq!(answers(&rules), answers(&whole));
    assert_eq!((rules.lane_read().len(), rules.pool_read().len()), (1, 1));
    // a runner, its logs kept parsed, is handed the kept rows and no copy, and the rules answer the same over them
    let common = whole.common().to_path_buf();
    crate::lane_log::tail::enable();
    let (runner, beside) = (
        super::Reading::new(common.clone()),
        super::Reading::new(common),
    );
    assert_eq!(answers(&runner), answers(&whole));
    let ((lane, pool), (same, too)) = (runner.logs(), beside.logs());
    assert!(std::sync::Arc::ptr_eq(&lane, &same) && std::sync::Arc::ptr_eq(&pool, &too));
}

// The logs as every reader of a reading gets them - the ranking's reads and its offer too - hold only the lines one of them can
// read: a `knob` in the lane's log, a `lane` in the pool's, is read by none.
#[test]
fn a_reading_parses_no_line_its_readers_never_read() {
    let t = TempDir::new("lane-reading-lines");
    let (common, _) = world(&t);
    let lane = karo_text::names::lane_dir(&common).join(karo_text::names::LANE_LOG);
    let pool = common.join(super::POOL_LOG);
    let mut text = std::fs::read_to_string(&lane).unwrap();
    let _ = writeln!(text, "{}", json!({"event": "knob", "name": "x"}));
    std::fs::write(&lane, text).unwrap();
    let mut text = std::fs::read_to_string(&pool).unwrap();
    let _ = writeln!(text, "{}", json!({"event": "lane", "tree": "/t"}));
    std::fs::write(&pool, text).unwrap();
    let (lane, pool) = super::Reading::new(common).logs();
    assert_eq!((lane.len(), pool.len()), (1, 1));
}

// A reading keeps the lines it read by the log's growth (`<common>/karo-cache`), and the next reads on from there: a line appended
// since is read, the kept ones still served.
#[test]
fn a_reading_keeps_its_lines_by_the_logs_growth() {
    let t = TempDir::new("lane-reading-kept");
    let (common, _) = world(&t);
    let _ = super::Reading::new(common.clone()).logs();
    let kept = std::fs::read_dir(common.join("karo-cache")).map_or(0, Iterator::count);
    assert_eq!(kept, 2, "one index a log");
    let lane = karo_text::names::lane_dir(&common).join(karo_text::names::LANE_LOG);
    let mut text = std::fs::read_to_string(&lane).unwrap();
    let batch = json!({"event": "batch", "batch": "461-2", "changes": []});
    let _ = writeln!(text, "{batch}");
    std::fs::write(&lane, text).unwrap();
    let (lane, pool) = super::Reading::new(common).logs();
    assert_eq!((lane.len(), pool.len()), (2, 1));
    assert_eq!(lane[1]["batch"], "461-2");
}

// The pool's hand-ins are folded over its appended lines (`<common>/karo-cache`), the briefs' kinds with them, so a reading parses
// no `take`, `make`, `adopt` or `brief` line: a build half's brief written before the last reading still marks the hand-in appended
// after it.
#[test]
fn a_reading_folds_the_hand_ins_and_parses_no_brief_line() {
    let t = TempDir::new("lane-reading-hand-ins");
    let (common, _) = world(&t);
    let pool = common.join(super::POOL_LOG);
    let mut text = std::fs::read_to_string(&pool).unwrap();
    for l in [
        json!({"event": "take", "tree": "/t/b1", "detail": "461 T13"}),
        json!({"event": "brief", "tree": "/t/b1", "detail": "461 T13", "kind": "build-half"}),
    ] {
        let _ = writeln!(text, "{l}");
    }
    std::fs::write(&pool, &text).unwrap();
    let first = super::Reading::new(common.clone());
    assert_eq!(first.pool().len(), 1, "the done line alone");
    assert_eq!(first.hand_ins().len(), 1);
    let done = json!({"event": "done", "handed_in": true, "tree": "/t/b1", "detail": "461 T13", "commit": "c13",
        "utc": "2026-11-28T02:00:00Z"});
    std::fs::write(&pool, format!("{text}{done}\n")).unwrap();
    let next = super::Reading::new(common.clone());
    let halves: Vec<bool> = next.hand_ins().iter().map(|h| h.build_half).collect();
    assert_eq!(halves, [false, true]);
    let folds = std::fs::read_dir(common.join("karo-cache"))
        .unwrap()
        .filter(|e| {
            e.as_ref()
                .unwrap()
                .file_name()
                .to_string_lossy()
                .starts_with("fold-")
        })
        .count();
    assert_eq!(folds, 1, "the hand-ins' fold kept");
}
