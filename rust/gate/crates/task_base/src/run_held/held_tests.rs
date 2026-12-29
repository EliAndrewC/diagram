// A brief's turn and a command's: a run-list builder at work, a launch record's builder, a lock another command holds, the runner's own
// brief of a tree a hand brief handed out, and a release's or a hold's turn.

use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use karo_os::tempdir::TempDir;
use karo_text::builder_pool::{self, Tree};
use serde_json::json;

use super::{briefing_path, briefing_within, enter, turn, unended, BRIEFS, HOLDS, STOPS};

// The brief's own time.
const NOW: &str = "2026-12-27T12:00:00Z";

// A held pid no test process has.
const OTHER: u32 = 999_999;

// A world: the git common directory and a `/proc` of its own.
fn world(tag: &str) -> (TempDir, PathBuf, PathBuf) {
    let t = TempDir::new(tag);
    let common = t.path().join(".git");
    let proc = t.path().join("proc");
    std::fs::create_dir_all(&common).unwrap();
    std::fs::create_dir_all(&proc).unwrap();
    (t, common, proc)
}

// The process `pid` under `proc`, its parent `parent`, alive with the lane's agent marker `marker` in its environment.
fn process(proc: &Path, pid: u64, parent: u64, marker: &str) {
    let at = proc.join(pid.to_string());
    std::fs::create_dir_all(&at).unwrap();
    std::fs::write(at.join("stat"), format!("{pid} (p) S {parent} 0 0")).unwrap();
    std::fs::write(at.join("environ"), format!("KARO_LANE_AGENT={marker}\0")).unwrap();
}

// The file at `path` written with `lines` alone, one JSON line each.
fn logged(path: &Path, lines: &[serde_json::Value]) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    let text: String = lines.iter().fold(String::new(), |mut folded, l| {
        let _ = writeln!(folded, "{l}");
        folded
    });
    std::fs::write(path, text).unwrap();
}

// The pool registry holding `tree` for 9001's T01.
fn held(common: &Path, tree: &Path) {
    let entry = Tree {
        tree: tree.to_path_buf(),
        feature: "9001".to_owned(),
        tasks: vec!["T01".to_owned()],
        since: String::new(),
    };
    builder_pool::write(common, &[entry]).unwrap();
}

// `hay` holds `needle`, else the test fails saying what it held (one line, so cover never names the message).
fn has(hay: &str, needle: &str) {
    assert!(hay.contains(needle), "{needle:?} is not in:\n{hay}");
}

fn t01() -> Vec<String> {
    vec!["T01".to_owned()]
}

// Catches a hand brief let through beside a run-list builder that lives, or held back by one that ended or is gone.
// Asserts BUILDER_BRIEF_FROM_TOOLING.one_builder_a_tree.
#[test]
fn a_hand_brief_is_refused_beside_a_living_run_list_builder() {
    let (_t, common, proc) = world("run-held-dispatch");
    let lane = karo_text::names::lane_dir(&common).join(karo_text::names::LANE_LOG);
    let dispatch = |task: &str, pid: u64, marker: &str, out: &str| json!({"event": "move", "move": super::DISPATCHED, "task": task, "pid": pid, "marker": marker, "agent_log": out, "builder": "b1", "utc": "2026-12-20T00:00:00Z"});
    logged(
        &lane,
        &[
            dispatch("9001 T01", 4242, "m1", "o1"),
            dispatch("9001 T01", 4343, "m2", "o2"),
            json!({"event": "move", "move": super::ENDED, "agent_log": "o2"}),
            dispatch("9001 T05", 4444, "m3", "o3"),
            // a line of another event that holds the moves' names is neither
            json!({"event": "note", "move": super::ENDED, "agent_log": "o1"}),
            json!({"event": "note", "move": super::DISPATCHED, "task": "9001 T01", "agent_log": "o4"}),
        ],
    );
    let open = unended(&common, "9001", &t01());
    assert_eq!(open.len(), 1);
    assert_eq!(open[0]["agent_log"], "o1");
    // its builder gone: nothing holds the task
    let (lock, runs) = enter(&common, (&proc, NOW), "9001", &t01()).unwrap();
    assert!(!runs && !lock.missed());
    drop(lock);
    process(&proc, 4242, 1, "m1");
    let why = enter(&common, (&proc, NOW), "9001", &t01()).unwrap_err();
    has(&why, "9001 T01 is the lane's runner's: its run-list builder m1 (pid 4242, output o1) works it in b1");
}

// Catches a hand brief let through while the runner's launch record names a living builder in the task's tree.
// Asserts BUILDER_BRIEF_FROM_TOOLING.one_builder_a_tree.
#[test]
fn a_hand_brief_is_refused_where_the_launch_record_names_a_living_builder() {
    let (t, common, proc) = world("run-held-launched");
    let tree = t.path().join("b1");
    held(&common, &tree);
    logged(
        &karo_lane_facts::launched::path(&common),
        &[json!({"tree": tree, "pid": 4242, "marker": "m1", "utc": "u1", "agent_log": "o1"})],
    );
    assert!(enter(&common, (&proc, NOW), "9001", &t01()).is_ok());
    process(&proc, 4242, 1, "m1");
    let why = enter(&common, (&proc, NOW), "9001", &t01()).unwrap_err();
    has(&why, "is held for 9001 T01 and the lane's runner's builder m1 (pid 4242, launched u1, output o1)");
}

// Catches a briefing lock another command holds read as free, the runner's own brief refused, or the runner's brief let into a
// tree a hand brief handed out with no report of its builder since.
// Asserts BUILDER_BRIEF_FROM_TOOLING.one_builder_a_tree.
#[test]
fn a_lock_another_holds_refuses_and_the_runner_s_own_brief_is_held_to_a_hand_brief_s_tree() {
    let (t, common, proc) = world("run-held-locked");
    let me = u64::from(std::process::id());
    // the runner's lock, held by a process this one is not under
    let runner = briefing_within(&common, "9001 T01", (OTHER, BRIEFS), 0.0);
    let why = enter(&common, (&proc, NOW), "9001", &t01()).unwrap_err();
    has(
        &why,
        &format!("9001 T01 is being briefed by the lane's runner (pid {OTHER})"),
    );
    drop(runner);
    let hold = briefing_within(&common, "9001 T01", (OTHER, HOLDS), 0.0);
    let why = enter(&common, (&proc, NOW), "9001", &t01()).unwrap_err();
    has(
        &why,
        &format!("9001 T01's briefing lock is taken by {HOLDS} (pid {OTHER}) now"),
    );
    drop(hold);
    // this process under the runner that holds the lock: the run list's own brief
    process(&proc, me, u64::from(OTHER), "");
    process(&proc, u64::from(OTHER), 1, "");
    let _runner = briefing_within(&common, "9001 T01", (OTHER, BRIEFS), 0.0);
    let (_, runs) = enter(&common, (&proc, NOW), "9001", &t01()).unwrap();
    assert!(runs);
    // ...refused where a hand brief handed the task's held tree out last, until a report of its builder is written since
    let tree = t.path().join("b1");
    held(&common, &tree);
    let pool_log = common.join(karo_text::names::POOL_LOG);
    let brief = |hand: bool| json!({"event": "brief", "tree": tree, "utc": "2020-01-01T00:00:00Z", "hand": hand});
    logged(&pool_log, &[brief(false)]);
    assert!(enter(&common, (&proc, NOW), "9001", &t01()).is_ok());
    logged(&pool_log, &[brief(true)]);
    let why = enter(&common, (&proc, NOW), "9001", &t01()).unwrap_err();
    has(
        &why,
        "was handed out for 9001 T01 by a hand brief at 2020-01-01T00:00:00Z",
    );
    std::fs::create_dir_all(common.join("karo-handoffs")).unwrap();
    std::fs::write(common.join("karo-handoffs/9001-T01-notes.md"), "").unwrap();
    std::fs::write(common.join("karo-handoffs/9001-T012.md"), "").unwrap();
    assert!(enter(&common, (&proc, NOW), "9001", &t01()).is_err());
    // the context cap's handoff, named by the task and its session alone, ends it as a report does
    let cap = common.join("karo-handoffs/T01-cc717185.md");
    std::fs::write(&cap, format!("tree {}\n", tree.display())).unwrap();
    assert!(enter(&common, (&proc, NOW), "9001", &t01()).is_ok());
    std::fs::remove_file(&cap).unwrap();
    std::fs::create_dir_all(common.join("karo-reports")).unwrap();
    std::fs::write(common.join("karo-reports/9001-T01-r1.md"), "").unwrap();
    assert!(enter(&common, (&proc, NOW), "9001", &t01()).is_ok());
}

// Catches a release's or a hold's turn that waits on its own lock, takes one another holds, or names the wrong holder.
#[test]
fn a_turn_passes_its_own_lock_and_names_another_s() {
    let (_t, common, proc) = world("run-held-turn");
    let me = std::process::id();
    let tasks = t01();
    let own = briefing_within(&common, "9001 T01", (me, BRIEFS), 0.0);
    let got = turn(&common, &proc, ("9001", &tasks), (STOPS, 0.0)).unwrap();
    assert!(got.0.is_empty());
    drop(own);
    let other = briefing_within(&common, "9001 T01", (OTHER, HOLDS), 0.0);
    // a second ask of a lock held is missed
    assert!(briefing_within(&common, "9001 T01", (me, BRIEFS), 0.0).missed());
    let why = turn(&common, &proc, ("9001", &tasks), (STOPS, 0.0)).unwrap_err();
    assert_eq!(why, format!("9001 T01's briefing lock is taken by {HOLDS} (pid {OTHER}): run this again once it ends"));
    // a lock stamped with a pid alone
    std::fs::write(briefing_path(&common, "9001", "T01"), "123").unwrap();
    let why = turn(&common, &proc, ("9001", &tasks), (STOPS, 0.0)).unwrap_err();
    has(&why, "taken by another command (pid 123)");
    drop(other);
    let got = turn(&common, &proc, ("9001", &tasks), (STOPS, 0.0)).unwrap();
    assert_eq!(got.0.len(), 1);
    let stamp = std::fs::read_to_string(briefing_path(&common, "9001", "T01")).unwrap();
    assert_eq!(stamp, format!("{me} {STOPS}"));
}

// Catches a lock that cannot be made read as one another holds: under a git directory that is a file, a turn and a brief hold
// nothing and pass.
#[test]
fn a_lock_that_cannot_be_made_holds_no_one() {
    let (t, _, proc) = world("run-held-blocked");
    let blocked = t.path().join("blocked");
    std::fs::write(&blocked, "").unwrap();
    let got = turn(&blocked, &proc, ("9001", &t01()), (STOPS, 0.0)).unwrap();
    assert!(got.0.is_empty());
    let (got, runs) = enter(&blocked, (&proc, NOW), "9001", &t01()).unwrap();
    assert!(got.0.is_empty() && !runs);
}

// Catches a file written after a stamp read as older than it, the kernel's file clock being up to a tick behind, and an earlier builder's
// file read as this one's.
#[test]
fn a_file_the_coarse_clock_dates_a_tick_before_its_stamp_was_written_after_it() {
    let stamp = 1_797_915_868.0;
    assert!(super::not_before(stamp, stamp));
    assert!(super::not_before(stamp + 5.0, stamp));
    assert!(super::not_before(stamp - 0.01, stamp));
    assert!(!super::not_before(stamp - 1.0, stamp));
}

// Catches the runner, or a builder of another tree, taken for the one launched here, and a dead one's record believed.
#[test]
fn a_command_works_here_only_under_the_living_builder_launched_into_the_tree() {
    let (_t, common, proc) = world("run-held-here");
    let (b1, b2) = (Path::new("/w/b1"), Path::new("/w/b2"));
    let launch = |tree: &Path, pid: u32| json!({"utc": "2026-12-26T07:07:35Z", "tree": tree, "pid": pid, "marker": "run-9001-T01", "agent_log": "/l/a.log"});
    let record = karo_lane_facts::launched::path(&common);
    logged(&record, &[launch(b1, 4242), launch(b2, 4343)]);
    process(&proc, 4242, 1, "run-9001-T01");
    process(&proc, 4343, 1, "run-9001-T01");
    // this process under a shell of b1's builder
    process(&proc, u64::from(std::process::id()), 4300, "run-9001-T01");
    process(&proc, 4300, 4242, "run-9001-T01");
    assert!(super::works_here(&common, &proc, b1));
    assert!(!super::works_here(&common, &proc, b2));
    assert!(!super::works_here(&common, &proc, Path::new("/w/b3")));
    std::fs::write(proc.join("4242/stat"), "4242 (p) Z 1 0 0").unwrap();
    assert!(!super::works_here(&common, &proc, b1));
}
