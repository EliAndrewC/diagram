// THE STOP'S GUARDS TOGETHER UNDER THE ONE-SECOND BUDGET (477 T648; the GM, 2026-12-16, 477 request.md "the Stop hooks under one
// second"): every guard that decides a `Stop`, run as the hook runs them - a process of its own, so each pattern's first build and
// each read from nothing is paid as a turn end pays it - over a coordinator's world in small: a transcript of some 20 MB whose GM
// message is at its start (the backward readers walk all of it), a cron pending (wakeup-hooks reads what the transcript gained), and
// a clone with a kept question, an open batch on its lane and a starter of its watchdog alive. The run - ONE process a Stop, every
// guard in it, as `l7r-hook Stop` runs them - is held whole under `timing::STOP_BUDGET_SECS`: its CPU seconds and its seconds spent
// not computing (a sleep, a lock, a child process) together, so a wait fails it as a heavy read does (the plan review of
// 2026-12-16: a CPU bar alone let the 10 s watchdog wait through, and two bars of a second each let two seconds through). Both
// figures are said on a red. The user-level hooks' share of the budget is theirs to hold (477 T673).
// GUARD_EDIT_OK: 477 T648 - adding an operation: the Stop's guards held to the one-second budget by a test

use std::path::{Path, PathBuf};
use std::process::Command;

use serde_json::{json, Value};

use crate::protocol::timing::STOP_BUDGET_SECS;
use crate::protocol::{run, Event};

// The variable naming the fixture's input file a child run decides.
const CHILD: &str = "L7R_STOP_BUDGET_INPUT";

// The process's CPU seconds so far, user and system, from `/proc/self/stat` (clock ticks of 1/100 s).
fn cpu() -> f64 {
    let stat = std::fs::read_to_string("/proc/self/stat").unwrap_or_default();
    let after = stat.rsplit(')').next().unwrap_or("");
    let fields: Vec<&str> = after.split_whitespace().collect();
    let tick = |i: usize| {
        fields
            .get(i)
            .and_then(|f| f.parse::<f64>().ok())
            .unwrap_or(0.0)
    };
    (tick(11) + tick(12)) / 100.0
}

// The coordinator's world in small, under `dir`: the clone `c` (its `.git`, a spec's kept question) and the transcript `t.jsonl`.
fn world(dir: &Path) -> (PathBuf, PathBuf) {
    std::fs::create_dir_all(dir.join("c/.git/l7r-lane")).unwrap();
    let clone = dir.join("c").canonicalize().unwrap();
    std::fs::create_dir_all(clone.join("specs/432-x")).unwrap();
    // the coordinator's tree, an open batch on its lane, and a starter of its watchdog alive in `proc` (its lock not yet taken)
    let pool =
        json!({"trees": [{"tree": clone, "feature": "", "tasks": ["coordinator"], "since": ""}]});
    std::fs::write(clone.join(".git/builder-pool.json"), pool.to_string()).unwrap();
    let batch = json!({"event": "batch", "batch": "461-1", "changes": ["abcdef1"]});
    std::fs::write(clone.join(".git/l7r-lane/lane.jsonl"), format!("{batch}\n")).unwrap();
    let starter = dir.join("proc/41");
    std::fs::create_dir_all(&starter).unwrap();
    std::fs::write(starter.join("cmdline"), "make\0watchdog\0").unwrap();
    std::os::unix::fs::symlink(&clone, starter.join("cwd")).unwrap();
    let kept = json!({"kind": "question", "status": "kept", "kept": "2026-12-16T00:00:00", "question": "which?"});
    std::fs::write(
        clone.join("specs/432-x/gm-review.jsonl"),
        format!("{kept}\n"),
    )
    .unwrap();
    let gm = json!({"type": "user", "timestamp": "2026-12-16T00:00:01Z", "message": {"content": "please run the lane"}});
    let mut lines = vec![gm.to_string()];
    let output = "x".repeat(900);
    for i in 0..10_000 {
        let id = format!("toolu_{i}");
        let call = json!({"type": "assistant", "message": {"content": [{"type": "tool_use", "id": id, "name": "Bash", "input": {"command": "git status --short"}}]}});
        let result = json!({"type": "user", "message": {"content": [{"type": "tool_result", "tool_use_id": id, "content": output}]}});
        lines.extend([call.to_string(), result.to_string()]);
    }
    let note = json!({"type": "user", "timestamp": "2026-12-16T20:00:00Z", "message": {"content": "<task-notification>done</task-notification>"}});
    let said = json!({"type": "assistant", "message": {"content": [{"type": "text", "text": "The batch landed; the lane is quiet."}]}});
    lines.extend([note.to_string(), said.to_string()]);
    let transcript = dir.join("t.jsonl");
    std::fs::write(&transcript, lines.join("\n") + "\n").unwrap();
    (clone, transcript)
}

// One child run: the Stop decided by every guard, its CPU seconds printed.
fn child(input: &Path) {
    let input: Value = serde_json::from_str(&std::fs::read_to_string(input).unwrap()).unwrap();
    let mut event = Event {
        name: "Stop".to_owned(),
        input,
    };
    let (began, at) = (cpu(), std::time::Instant::now());
    let _ = run(&mut event, &crate::guards());
    let (used, wall) = (cpu() - began, at.elapsed().as_secs_f64());
    println!("T648 cpu {used:.3} wait {:.3}", (wall - used).max(0.0));
}

// This test run again as a process of its own on `input`, its printed CPU and waiting seconds read.
fn spawn(input: &Path, clone: &Path, log: &Path) -> (f64, f64) {
    let out = Command::new(std::env::current_exe().unwrap())
        .args([
            "--exact",
            "stop_budget::the_stop_s_guards_together_take_under_the_budget",
            "--include-ignored",
            "--nocapture",
        ])
        .current_dir(clone)
        .env(CHILD, input)
        .env("GUARD_LOG_DIR", log)
        .env("POOL_IDLE_ROOT", clone)
        .env("POOL_IDLE_PROC", log.with_file_name("proc"))
        .env_remove(crate::shared::lane_wake::agent::ENV)
        .env_remove("L7R_MESSAGE_CORPUS")
        .output()
        .unwrap();
    let text = String::from_utf8_lossy(&out.stdout);
    let line = text.lines().find_map(|l| l.strip_prefix("T648 cpu "));
    let mut figures = line
        .unwrap_or("")
        .split(" wait ")
        .map(|s| s.trim().parse().unwrap_or(f64::MAX));
    (
        figures.next().unwrap_or(f64::MAX),
        figures.next().unwrap_or(f64::MAX),
    )
}

// The Stop's guards together, a process of their own, after a first Stop of the same session (what wakeup-hooks keeps of the
// transcript is a turn end's normal state), take under the budget's seconds, computing and waiting together. Off the plain run
// (477 T711): on a loaded machine its debug build measured 4.656 s (3.000 CPU, 1.656 waiting) where live Stops took 0.46 s
// median the same night, and that red froze every promotion; run it by `-- --include-ignored stop_budget`.
#[test]
#[ignore = "477 T711: a load-sensitive time bar, kept off the tier's path"]
fn the_stop_s_guards_together_take_under_the_budget() {
    if let Some(input) = std::env::var_os(CHILD) {
        child(Path::new(&input));
        return;
    }
    let dir = crate::shared::tempdir::TempDir::new("guard-stop-budget");
    let (clone, transcript) = world(dir.path());
    let input = json!({"hook_event_name": "Stop", "session_id": "budget", "transcript_path": transcript, "cwd": clone,
        "stop_hook_active": false, "last_assistant_message": "The batch landed; the lane is quiet.",
        "session_crons": [{"id": "c1", "prompt": "/loop check the lane", "schedule": "*/5 * * * *"}]});
    let path = dir.join("input.json");
    std::fs::write(&path, input.to_string()).unwrap();
    let log = dir.join("log");
    let _ = spawn(&path, &clone, &log);
    let (took, waited) = spawn(&path, &clone, &log);
    let said = format!("{:.3} s: {took:.3} CPU, {waited:.3} waiting", took + waited);
    assert!(took + waited < STOP_BUDGET_SECS, "{said}");
}
