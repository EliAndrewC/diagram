// The Stop's guards together under the one-second budget: the guard as it is shipped, `karo-guard Stop`, run as the hook runs it, so that
// each pattern's first build and each read from nothing is paid as a turn end pays it. It decides over a coordinator's world in small: a
// transcript of some 11 MB whose GM message is at its start (the backward readers walk all of it), a cron pending (wakeup-hooks reads
// what the transcript gained), and a clone with a kept question, an open batch on its lane and a starter of its watchdog alive.
//
// The guard asked is the tools' kept build, the one the hooks run, or the one `GUARD` names, so a change is asked of a guard built from it.
// Never this test's own binary: the budget is a claim of the shipped build, and asking a test build held the guard's crates optimized in
// every builder's compile (S1906).
//
// The run is held under `timing::STOP_BUDGET_SECS` by its CPU seconds and its seconds spent not computing (a sleep, a lock, a child
// process) together, so that a wait fails it as a heavy read does: a bar on the CPU alone would let a sleeping guard through, and a bar
// on each would let twice the budget through. Both figures are said on a red. The user-level hooks' share of the budget is not held here.
// PROCESS: STOP_HOOKS_TIME_BUDGET.stop_under_a_second

use std::path::{Path, PathBuf};
use std::process::Command;

use serde_json::{json, Value};

use karo_hooks::protocol::timing::STOP_BUDGET_SECS;

// The CPU seconds, user and system, of the children this process has waited on, and of theirs, from `/proc/self/stat` (clock ticks of 1/100 s).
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
    (tick(13) + tick(14)) / 100.0
}

// The coordinator's world in small, under `dir`: the clone `c` (its `.git`, a spec's kept question) and the transcript `t.jsonl`.
fn world(dir: &Path) -> (PathBuf, PathBuf) {
    std::fs::create_dir_all(dir.join("c/.git/karo-lane")).unwrap();
    let clone = dir.join("c").canonicalize().unwrap();
    std::fs::create_dir_all(clone.join("specs/432-x")).unwrap();
    // the coordinator's tree, an open batch on its lane, and a starter of its watchdog alive in `proc` (its lock not yet taken)
    let pool =
        json!({"trees": [{"tree": clone, "feature": "", "tasks": ["coordinator"], "since": ""}]});
    std::fs::write(clone.join(".git/builder-pool.json"), pool.to_string()).unwrap();
    let batch = json!({"event": "batch", "batch": "461-1", "changes": ["abcdef1"]});
    std::fs::write(
        clone.join(".git/karo-lane/lane.jsonl"),
        format!("{batch}\n"),
    )
    .unwrap();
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

// The guard asked: `GUARD`'s, else the tools' kept one (`scripts/hooks/lib/tool-source.sh`).
fn shipped() -> PathBuf {
    let set = |name: &str| std::env::var_os(name).map(PathBuf::from);
    let tools =
        || set("KARO_TOOLS_DIR").unwrap_or_else(|| set("HOME").unwrap().join(".cache/l7r-tools"));
    set("GUARD").unwrap_or_else(|| karo_os::kept_build::link(&tools()).join("karo-guard"))
}

// One Stop of the guard on `input`, its logs and state kept in `log`: its CPU seconds and its seconds waiting. It must have ended as a
// hook does (0, or 2 for a block) and left the row `(all)` of its guards' seconds, or no guard decided and the figures say nothing.
fn stop(input: &Path, clone: &Path, log: &Path) -> (f64, f64) {
    let rows = log.join("stop-timing.tsv");
    let _ = std::fs::remove_file(&rows);
    let (began, at) = (cpu(), std::time::Instant::now());
    let out = Command::new(shipped())
        .arg("Stop")
        .stdin(std::fs::File::open(input).unwrap())
        .current_dir(clone)
        .env("HOME", log)
        .env("GUARD_LOG_DIR", log)
        .env("KARO_EVENTS_DIR", log)
        .env("MEASURE_STATE_DIR", log)
        .env("KARO_SELF_CHECK", "1")
        .env("POOL_IDLE_ROOT", clone)
        .env("POOL_IDLE_PROC", log.with_file_name("proc"))
        .env_remove(karo_lane_facts::agent::ENV)
        .env_remove("KARO_MESSAGE_CORPUS")
        .output()
        .unwrap();
    let (used, wall) = (cpu() - began, at.elapsed().as_secs_f64());
    assert!(matches!(out.status.code(), Some(0 | 2)), "{out:?}");
    let rows = std::fs::read_to_string(rows).unwrap_or_default();
    assert!(rows.contains("\t(all)\t"), "no guard decided: {rows}");
    (used, (wall - used).max(0.0))
}

// The shipped guard's Stop, after a first Stop of the same session (what wakeup-hooks keeps of the transcript is a turn end's normal
// state), takes under the budget's seconds, computing and waiting together. It is ignored in the plain run because a loaded machine lengthens it past the bar, and a red there stops every promotion.
// Asserts STOP_HOOKS_TIME_BUDGET.stop_under_a_second.
#[test]
#[ignore = "477 T711: a load-sensitive time bar, kept off the tier's path"]
fn the_stop_s_guards_together_take_under_the_budget() {
    let dir = karo_os::tempdir::TempDir::new("guard-stop-budget");
    let (clone, transcript) = world(dir.path());
    let input = json!({"hook_event_name": "Stop", "session_id": "budget", "transcript_path": transcript, "cwd": clone,
        "stop_hook_active": false, "last_assistant_message": "The batch landed; the lane is quiet.",
        "session_crons": [{"id": "c1", "prompt": "/loop check the lane", "schedule": "*/5 * * * *"}]});
    let path = dir.join("input.json");
    std::fs::write(&path, input.to_string()).unwrap();
    let log = dir.join("log");
    std::fs::create_dir_all(&log).unwrap();
    let _ = stop(&path, &clone, &log);
    let (took, waited) = stop(&path, &clone, &log);
    let said = format!("{:.3} s: {took:.3} CPU, {waited:.3} waiting", took + waited);
    println!("the Stop's guards: {said}");
    assert!(took + waited < STOP_BUDGET_SECS, "{said}");
}
