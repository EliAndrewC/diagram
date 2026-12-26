// A runner's builder read silent by its tree's transcripts - a run-list builder and a batch's fix-up builder, alive by pid and
// marker, silent from the later of its transcripts' newest write and its dispatch.

use std::path::Path;
use std::time::{Duration, UNIX_EPOCH};

use serde_json::{json, Value};

use super::{bound, builders, repairs_sent, silent, transcript_written, Builder, Silent, SILENT_S};
use crate::lane_log::batches;
use l7r_os::tempdir::TempDir;

// A stand-in builder the test started itself (`sleep 300` under `sh`, its own group), marker `mark`; its group killed when dropped.
struct Child(u32, Option<std::thread::JoinHandle<()>>);

impl Child {
    fn start(mark: &str) -> Self {
        use std::os::unix::process::CommandExt as _;
        let mut child = std::process::Command::new("sh")
            .args(["-c", "sleep 300 & wait"])
            .env(l7r_lane_facts::agent::ENV, mark)
            .stdin(std::process::Stdio::null())
            .process_group(0)
            .spawn()
            .unwrap();
        let pid = child.id();
        let waiter = std::thread::spawn(move || {
            let _ = child.wait();
        });
        // up to 5 s, a look every 5 ms (`poll::until`: every line covered whether the child stood alive at once or not)
        let _ = l7r_base::poll::until(Duration::from_secs(5), Duration::from_millis(5), || {
            l7r_lane_facts::agent::lives(Path::new("/proc"), u64::from(pid), mark)
        });
        Self(pid, Some(waiter))
    }
}

impl Drop for Child {
    fn drop(&mut self) {
        // the test's own child's group, its pid above 1
        l7r_os::signal::send(
            l7r_os::signal::Target::Group(self.0),
            l7r_os::signal::SIGKILL,
        );
        if let Some(w) = self.1.take() {
            let _ = w.join();
        }
    }
}

// A file at `path` (its directories made) written at epoch second `at`.
fn written(path: &Path, at: u64) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, "{}\n").unwrap();
    std::fs::File::options()
        .write(true)
        .open(path)
        .unwrap()
        .set_modified(UNIX_EPOCH + Duration::from_secs(at))
        .unwrap();
}

// The lane's log lines of one run-list dispatch and one fix-up batch's builder, both at [`DISPATCHED`].
fn log(run_pid: u32, fix_pid: u32) -> Vec<Value> {
    vec![
        json!({"utc": "2026-12-14T04:00:00Z", "event": "move", "move": "run-dispatch", "task": "477 T513", "pid": run_pid, "agent_log": "/a/1.log", "builder": "/diagram/.worktrees/b2", "marker": "run-477-T513"}),
        json!({"utc": "2026-12-14T03:00:00Z", "event": "batch", "batch": "lane-469"}),
        json!({"utc": "2026-12-14T03:30:00Z", "event": "fixup", "batch": "lane-469", "repair": "r515", "ref": "refs/l7r/batch/lane-469"}),
        json!({"utc": "2026-12-14T04:00:00Z", "event": "owed", "batch": "lane-469", "repair": "r515", "line": "x", "moved": true, "pid": fix_pid, "agent_log": "/a/2.log", "builder": "/diagram/.worktrees/b4"}),
    ]
}

const DISPATCHED: f64 = 1_797_220_800.0;

// Asserts LANE_AGENT_ENDED_BY_RUNNER.silent_ended.
#[test]
fn the_bound_is_the_knob_s_or_six_hundred_seconds() {
    assert!((bound(&|_| None) - SILENT_S).abs() < f64::EPSILON);
    assert!((bound(&|_| Some("90".into())) - 90.0).abs() < f64::EPSILON);
    assert!((bound(&|_| Some("-1".into())) - SILENT_S).abs() < f64::EPSILON);
    assert!((bound(&|_| Some("x".into())) - SILENT_S).abs() < f64::EPSILON);
}

#[test]
fn the_builders_are_the_open_run_dispatches_and_the_fixing_batch_s_moved_builder() {
    let mut lines = log(11, 12);
    let found = builders(&lines, &batches(&lines));
    assert_eq!(found.len(), 2, "{found:?}");
    assert_eq!(found[0].task.as_deref(), Some("477 T513"));
    assert_eq!(found[0].pid, 11);
    assert!((found[0].started - DISPATCHED).abs() < 1.0);
    assert_eq!(found[1].batch.as_deref(), Some("lane-469"));
    assert_eq!(found[1].work, "the fix-up of lane-469 (repair r515)");
    assert_eq!(found[1].tree, "/diagram/.worktrees/b4");
    // ended, a pid that is no number, an unmoved owed line: none
    lines.push(json!({"event": "move", "move": "run-ended", "agent_log": "/a/1.log"}));
    lines.push(json!({"event": "move", "move": "run-dispatch", "task": "477 T9", "pid": "x"}));
    lines.push(json!({"utc": "2026-12-14T05:00:00Z", "event": "owed", "batch": "lane-469", "repair": "r515", "line": "y"}));
    let none = builders(&lines, &batches(&lines));
    assert!(none.is_empty(), "{none:?}");
    // a moved line with no pid: none
    let mut lines = log(11, 12);
    lines[3]["pid"] = json!(null);
    assert_eq!(builders(&lines, &batches(&lines)).len(), 1);
}

// Asserts LANE_AGENT_ENDED_BY_RUNNER.silent_ended.
#[test]
fn a_tree_s_transcripts_are_read_three_levels_down() {
    let d = TempDir::new("t515-transcripts");
    let home = d.path();
    assert_eq!(transcript_written(home, "/diagram/.worktrees/b2"), None);
    let dir = home.join(".claude/projects/-diagram--worktrees-b2");
    written(&dir.join("s.jsonl"), 1_000);
    written(&dir.join("s/subagents/a.jsonl"), 2_000);
    written(&dir.join("s/x/y/z/deep.jsonl"), 9_000);
    assert_eq!(
        transcript_written(home, "/diagram/.worktrees/b2"),
        Some(2_000.0)
    );
}

// A live builder whose tree's transcripts stand unwritten past the bound reads silent, its silence counted from the later of the
// newest write and its dispatch; one written within the bound, or gone, does not.
// Asserts LANE_AGENT_ENDED_BY_RUNNER.silent_ended.
#[test]
fn a_live_builder_whose_transcript_stands_unwritten_past_the_bound_reads_silent() {
    let d = TempDir::new("t515-silent");
    let home = d.path();
    let run = Child::start("run-477-T513");
    let fix = Child::start("lane-469");
    let lines = log(run.0, fix.0);
    let proc = Path::new("/proc");
    // a transcript older than the dispatch: an earlier builder's, read as the dispatch
    written(
        &home.join(".claude/projects/-diagram--worktrees-b2/old.jsonl"),
        1_000,
    );
    // the fix-up builder wrote ten minutes after its dispatch
    #[allow(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a fixed epoch second"
    )]
    let ten = DISPATCHED as u64 + 600;
    written(
        &home.join(".claude/projects/-diagram--worktrees-b4/s.jsonl"),
        ten,
    );
    assert!(silent(
        (&lines, &batches(&lines)),
        proc,
        home,
        DISPATCHED + 599.0,
        SILENT_S
    )
    .is_empty());
    let at = DISPATCHED + 1_000.0;
    let found = silent((&lines, &batches(&lines)), proc, home, at, SILENT_S);
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(found[0].builder.pid, run.0);
    assert!((found[0].since - DISPATCHED).abs() < 1.0);
    let later = silent(
        (&lines, &batches(&lines)),
        proc,
        home,
        DISPATCHED + 5.0 * 3600.0,
        SILENT_S,
    );
    assert_eq!(later.len(), 2, "{later:?}");
    assert!((later[1].since - (DISPATCHED + 600.0)).abs() < 1.0);
    drop(run);
    let gone = silent(
        (&lines, &batches(&lines)),
        proc,
        home,
        DISPATCHED + 5.0 * 3600.0,
        SILENT_S,
    );
    assert_eq!(gone.len(), 1, "{gone:?}");
    drop(fix);
}

#[test]
fn a_silent_builder_is_said_by_its_work_tree_pid_and_minutes() {
    let s = Silent {
        builder: Builder {
            work: "477 T513".into(),
            task: Some("477 T513".into()),
            batch: None,
            pid: 42,
            marker: "run-477-T513".into(),
            tree: "/diagram/.worktrees/b2".into(),
            agent_log: "/a/1.log".into(),
            started: 0.0,
        },
        since: 0.0,
    };
    assert_eq!(
        s.said(19_200.0),
        "the runner's builder for 477 T513 in /diagram/.worktrees/b2 (pid 42) has written no transcript for 320 minutes"
    );
}

// A repair is sent while its last run-list dispatch has no end; a task's own dispatch, a refusal and another event are none.
#[test]
fn a_repair_is_sent_from_its_last_dispatch_to_its_end() {
    let mv = |m: &str, task: &str, log: &str| json!({"event": "move", "move": m, "task": task, "agent_log": log});
    let r655 = "497 T29 (repair r655)";
    let mut lines = vec![
        mv("run-dispatch", r655, "/a/1"),
        mv("run-dispatch", "main r521 (repair r521)", "/a/2"),
        mv("run-dispatch", "497 T34", "/a/3"),
        mv("run-refused", "497 T30 (repair r656)", "/a/4"),
        json!({"event": "owed", "task": "497 T31 (repair r657)"}),
    ];
    assert_eq!(repairs_sent(&lines), ["r521", "r655"]);
    lines.push(mv("run-ended", r655, "/a/1"));
    assert_eq!(repairs_sent(&lines), ["r521"]);
    // sent again, and the earlier dispatch's end read late: the last one speaks
    lines.push(mv("run-dispatch", r655, "/a/5"));
    lines.push(mv("run-ended", r655, "/a/1"));
    assert_eq!(repairs_sent(&lines), ["r521", "r655"]);
}

// Would catch the whole log searched again for each dispatch: its runner's sweep, and the restart behind it, then stood two minutes at 2,068
// dispatches in 50,842 rows.
#[test]
fn the_ended_dispatches_of_a_long_log_are_told_in_one_pass() {
    let row = |m: &str, n: usize| json!({"utc": "2026-12-14T04:00:00Z", "event": "move", "move": m, "task": "477 T1", "pid": 11, "agent_log": format!("/a/{n}.log")});
    let mut lines: Vec<Value> = (0..4_000).map(|n| row("run-dispatch", n)).collect();
    lines.extend((0..40_000).map(|_| json!({"event": "run"})));
    lines.extend((1..4_000).map(|n| row("run-ended", n)));
    let began = std::time::Instant::now();
    let left = builders(&lines, &[]);
    assert_eq!(left.len(), 1);
    assert_eq!(left[0].agent_log, "/a/0.log");
    // a pass takes well under a second; a search for each takes minutes
    assert!(began.elapsed() < Duration::from_secs(15));
}
