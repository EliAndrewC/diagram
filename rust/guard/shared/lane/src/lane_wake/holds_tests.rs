// What the lane holds for its coordinator: an open batch, read as `lane_log::state_of` reads it, and a waiting hand-in - a
// landed, ejected or superseded one holding nothing, nor one on the base `clone` with no runner.

use std::path::{Path, PathBuf};
use std::process::Command;

use serde_json::json;

use super::holds;
use karo_lane_facts::runner::RUNNER_LOCK;
use karo_os::tempdir::TempDir;
use karo_os::tool::flock;
use karo_text::names::lane_dir;
use karo_text::names::LANE_LOG;

fn lane(common: &Path, lines: &[serde_json::Value]) {
    std::fs::create_dir_all(lane_dir(common)).unwrap();
    let text: String = lines.iter().map(|l| l.to_string() + "\n").collect();
    std::fs::write(lane_dir(common).join(LANE_LOG), text).unwrap();
}

// A checkout of the develop branch layout at `t`: its git common directory, whose registry names the coordinator's tree under
// `.worktrees/`. Returns the common directory.
fn checkout(t: &TempDir) -> PathBuf {
    let common = t.path().join(".git");
    let coordinator = t.path().join(".worktrees/coordinator");
    std::fs::create_dir_all(&common).unwrap();
    let entry = karo_text::builder_pool::Tree {
        tree: coordinator.clone(),
        feature: String::new(),
        tasks: vec![karo_text::builder_pool::COORDINATOR.to_owned()],
        since: String::new(),
    };
    karo_text::builder_pool::write(&common, &[entry]).unwrap();
    common
}

// `git -C <repo> <args>`'s trimmed stdout, the repository held in memory (`testkit::git`).
fn git(repo: &Path, args: &[&str]) -> String {
    if args.first() == Some(&"init") {
        assert!(karo_os::testkit::git::run(&repo.to_string_lossy(), args).ok());
        return String::new();
    }
    let out = karo_os::spawn::output(Command::new("git").arg("-C").arg(repo).args(args)).unwrap();
    String::from_utf8_lossy(&out.stdout).trim().to_owned()
}

// A repository with one empty commit a subject, their shas.
fn repo(t: &TempDir, subjects: &[&str]) -> Vec<String> {
    git(t.path(), &["init", "-q"]);
    let commit = |s: &&str| {
        let who = ["-c", "user.name=t", "-c", "user.email=t@t"];
        let what = ["commit", "-q", "--allow-empty", "-m", s];
        git(t.path(), &[&who[..], &what[..]].concat());
        git(t.path(), &["rev-parse", "HEAD"])
    };
    subjects.iter().map(commit).collect()
}

fn done(commit: &str, detail: &str) -> String {
    format!(
        "{}\n",
        json!({"event": "done", "handed_in": true, "detail": detail, "commit": commit, "utc": "2026-11-28T01:00:00Z"})
    )
}

#[test]
fn an_open_batch_is_held_until_it_lands_or_stops_and_a_resumed_one_again() {
    let t = TempDir::new("lane-holds-batch");
    let common = checkout(&t);
    assert_eq!(holds(&common), None);
    let batch = json!({"event": "batch", "batch": "461-1", "changes": ["abcdef1"]});
    lane(&common, std::slice::from_ref(&batch));
    assert_eq!(holds(&common).as_deref(), Some("batch 461-1 is open"));
    // its own owed line, or another batch's landed line, ends nothing
    let owed = json!({"event": "owed", "batch": "461-1", "line": "x"});
    let other = json!({"event": "landed", "batch": "461-0"});
    lane(&common, &[batch.clone(), owed, other]);
    assert_eq!(holds(&common).as_deref(), Some("batch 461-1 is open"));
    for end in ["landed", "stop"] {
        let ended = json!({"event": end, "batch": "461-1"});
        lane(&common, &[batch.clone(), ended.clone()]);
        assert_eq!(holds(&common), None);
        // a carry after a stop: the batch resumed, open again
        let carry = json!({"event": "carry", "batch": "461-1"});
        lane(&common, &[batch.clone(), ended, carry]);
        assert_eq!(holds(&common).as_deref(), Some("batch 461-1 is open"));
    }
}

#[test]
fn a_waiting_hand_in_is_held_until_the_lane_s_lines_say_it_ended() {
    let t = TempDir::new("lane-holds-hand-in");
    let shas = repo(&t, &["one", "two"]);
    let common = checkout(&t);
    git(
        t.path(),
        &["update-ref", "refs/karo/done/461-T12", &shas[0]],
    );
    std::fs::write(common.join("builder-pool.log"), done(&shas[0], "461 T12")).unwrap();
    lane(&common, &[json!({"event": "start"})]);
    // no runner lives: held all the same, since one is owed
    let want = format!("hand-in 461 T12 ({}) waiting", &shas[0][..10]);
    assert_eq!(holds(&common), Some(want));
    // landed, or ejected, by the lane's own lines: nothing held
    let landed = json!({"event": "landed", "batch": "461-1", "landed": [shas[0]]});
    lane(&common, &[landed]);
    assert_eq!(holds(&common), None);
    let eject =
        json!({"event": "eject", "batch": "461-1", "change": &shas[0][..7], "repair": "r1"});
    lane(&common, &[eject]);
    assert_eq!(holds(&common), None);
    let out = json!({"event": "landed", "batch": "461-1", "landed": [], "ejected": [shas[0]]});
    lane(&common, &[out]);
    assert_eq!(holds(&common), None);
    // a stopped batch's hand-in waits, as the lane's state reads it
    let batch = json!({"event": "batch", "batch": "461-1", "changes": [shas[0]]});
    lane(
        &common,
        &[batch, json!({"event": "stop", "batch": "461-1"})],
    );
    assert!(holds(&common).is_some_and(|h| h.starts_with("hand-in 461 T12 (")));
    // a later hand-in of the task supersedes it and waits itself (a commit's repeated line read once); off the lane, nothing held
    lane(&common, &[json!({"event": "start"})]);
    let log =
        done(&shas[0], "461 T12") + &done(&shas[0], "461 T12") + &done(&shas[1], "461 T12,T14");
    std::fs::write(common.join("builder-pool.log"), log).unwrap();
    git(
        t.path(),
        &["update-ref", "refs/karo/done/461-T12", &shas[1]],
    );
    let want = format!("hand-in 461 T12,T14 ({}) waiting", &shas[1][..10]);
    assert_eq!(holds(&common), Some(want.clone()));
    // the earlier one still on the lane by a stopped batch's line: superseded by the later hand-in of its task, not held
    let batch = json!({"event": "batch", "batch": "461-2", "changes": [shas[0]]});
    lane(
        &common,
        &[batch, json!({"event": "stop", "batch": "461-2"})],
    );
    assert_eq!(holds(&common), Some(want));
    git(t.path(), &["update-ref", "-d", "refs/karo/done/461-T12"]);
    assert_eq!(holds(&common), None);
}

// Every hand-in starts the runner, so a waiting hand-in no runner serves - its start failed, perhaps
// before the lane wrote any line - holds the stop, which keeps armed the wait that says the death.
#[test]
fn a_waiting_hand_in_holds_with_no_runner_and_no_lane_log() {
    let t = TempDir::new("lane-holds-origin");
    let shas = repo(&t, &["one"]);
    let common = checkout(&t);
    git(
        t.path(),
        &["update-ref", "refs/karo/done/461-T12", &shas[0]],
    );
    // no hand-in on the pool's log yet: nothing held
    assert_eq!(holds(&common), None);
    std::fs::write(common.join("builder-pool.log"), done(&shas[0], "461 T12")).unwrap();
    let want = format!("hand-in 461 T12 ({}) waiting", &shas[0][..10]);
    assert_eq!(holds(&common), Some(want.clone()));
    // with the lane's log, a runner that idled out: the same
    let idle = [
        json!({"event": "start"}),
        json!({"event": "stop", "why": "idle"}),
    ];
    lane(&common, &idle);
    assert_eq!(holds(&common), Some(want));
    // landed by the lane: nothing held
    let landed = json!({"event": "landed", "batch": "461-1", "landed": [shas[0]]});
    lane(&common, &[landed]);
    assert_eq!(holds(&common), None);
}

// A `knob` line is no batch's and no hand-in's: inside an open batch it changes nothing held.
#[test]
fn a_knob_line_on_the_lane_s_log_changes_nothing_held() {
    let t = TempDir::new("lane-holds-knob");
    let common = checkout(&t);
    let batch = json!({"event": "batch", "batch": "461-1", "changes": ["abcdef1"]});
    let knob = json!({"event": "knob", "knob": "review-tier", "from": "builder", "to": "develop-to-main", "why": "w", "who": "E"});
    lane(&common, &[batch.clone(), knob.clone()]);
    assert_eq!(holds(&common).as_deref(), Some("batch 461-1 is open"));
    let landed = json!({"event": "landed", "batch": "461-1"});
    lane(&common, &[batch, landed, knob]);
    assert_eq!(holds(&common), None);
}

// A hand-in `origin/main` already holds by ancestry - landed by a develop snapshot while its done ref stands - waits on nothing, so
// it holds no Stop; one main does not hold still does.
#[test]
fn a_hand_in_origin_main_already_holds_holds_nothing() {
    let t = TempDir::new("lane-holds-on-main");
    let shas = repo(&t, &["one", "two"]);
    let common = t.path().join(".git");
    git(
        t.path(),
        &["update-ref", "refs/karo/done/461-T12", &shas[0]],
    );
    git(
        t.path(),
        &["update-ref", "refs/karo/done/461-T13", &shas[1]],
    );
    let log = done(&shas[0], "461 T12") + &done(&shas[1], "461 T13");
    std::fs::write(common.join("builder-pool.log"), log).unwrap();
    git(
        t.path(),
        &["update-ref", "refs/remotes/origin/main", &shas[0]],
    );
    let want = format!("hand-in 461 T13 ({}) waiting", &shas[1][..10]);
    assert_eq!(holds(&common), Some(want));
    git(
        t.path(),
        &["update-ref", "refs/remotes/origin/main", &shas[1]],
    );
    assert_eq!(holds(&common), None);
}

// A hand-in kept on its handout's task branch waits as one under a done ref does - the branch read by `task_refs`, here a two-task
// branch with no done ref beside it.
#[test]
fn a_hand_in_kept_on_a_task_branch_waits_as_one_under_a_done_ref() {
    let t = TempDir::new("lane-holds-branch");
    let shas = repo(&t, &["one"]);
    let common = t.path().join(".git");
    std::fs::write(
        common.join("builder-pool.log"),
        done(&shas[0], "461 T12,T14"),
    )
    .unwrap();
    assert_eq!(holds(&common), None);
    git(
        t.path(),
        &["update-ref", "refs/heads/task/461-T12+T14", &shas[0]],
    );
    let want = format!("hand-in 461 T12,T14 ({}) waiting", &shas[0][..10]);
    assert_eq!(holds(&common), Some(want));
}

// Validation switched off, an open batch is parked - no hold - and a hand-in waits only until `develop` holds it, main not moving
// no stall; its line names the switch.
// Asserts VALIDATION_STOPS_APART.no_stall_said.
#[test]
fn validation_off_parks_an_open_batch_and_a_hand_in_waits_only_for_develop() {
    let t = TempDir::new("lane-holds-validation");
    let shas = repo(&t, &["one", "two"]);
    let common = checkout(&t);
    let coordinator = t.path().join(".worktrees/coordinator");
    git(
        t.path(),
        &["update-ref", "refs/remotes/origin/main", &shas[0]],
    );
    git(t.path(), &["update-ref", "refs/heads/develop", &shas[0]]);
    git(t.path(), &["update-ref", "refs/karo/done/489-T1", &shas[1]]);
    std::fs::write(common.join("builder-pool.log"), done(&shas[1], "489 T1")).unwrap();
    let batch = json!({"event": "batch", "batch": "lane-569", "changes": ["abcdef1"]});
    lane(&common, &[json!({"event": "start"}), batch]);
    assert_eq!(holds(&common).as_deref(), Some("batch lane-569 is open"));
    let record = json!({"validation": {"state": "off", "why": "the GM: main can wait", "who": "E", "utc": "2026-12-17T19:00:00Z"}});
    karo_os::testkit::knobs::write(&coordinator, &record.to_string());
    // the batch parked holds nothing; the hand-in develop lacks still waits, the switch named
    let held = holds(&common).unwrap();
    let head = format!(
        "hand-in 489 T1 ({}) waiting to reach develop - validation is OFF by the switch (",
        &shas[1][..10]
    );
    assert!(held.starts_with(&head), "{held}");
    assert!(held.ends_with(", by E: the GM: main can wait)"), "{held}");
    // once develop holds it, nothing: origin/main behind it is no stall
    git(t.path(), &["update-ref", "refs/heads/develop", &shas[1]]);
    assert_eq!(holds(&common), None);
}

// A waiting hand-in holds the Stop while a supervisor restarts the runner - its lock
// (`karo-lane/supervise-lane.lock`) held, the runner's free - as while the runner lives: the restart serves it within the grace.
#[test]
fn a_waiting_hand_in_is_held_while_the_supervisor_restarts_the_runner() {
    let t = TempDir::new("lane-holds-restart");
    let shas = repo(&t, &["one"]);
    let common = checkout(&t);
    git(
        t.path(),
        &["update-ref", "refs/karo/done/461-T12", &shas[0]],
    );
    std::fs::write(common.join("builder-pool.log"), done(&shas[0], "461 T12")).unwrap();
    lane(&common, &[json!({"event": "start"})]);
    let lock = std::fs::File::create(lane_dir(&common).join("supervise-lane.lock")).unwrap();
    assert!(flock(&lock, "-x"));
    let want = format!("hand-in 461 T12 ({}) waiting", &shas[0][..10]);
    assert_eq!(holds(&common), Some(want));
    assert!(super::runner_restarting(&common) && !karo_lane_facts::runner::runner_lives(&common));
    // the correctness tier's supervisor is not the lane's
    assert!(flock(&lock, "-u"));
    let check = std::fs::File::create(lane_dir(&common).join("supervise-check.lock")).unwrap();
    assert!(flock(&check, "-x"));
    assert!(super::check_restarting(&common) && !super::runner_restarting(&common));
    assert!(flock(&check, "-u"));
    // a runner living is not restarting, its supervisor's lock held or not
    let runner = std::fs::File::create(lane_dir(&common).join(RUNNER_LOCK)).unwrap();
    assert!(flock(&runner, "-x") && flock(&lock, "-x"));
    assert!(!super::runner_restarting(&common));
    assert!(flock(&runner, "-u") && flock(&lock, "-u"));
}
