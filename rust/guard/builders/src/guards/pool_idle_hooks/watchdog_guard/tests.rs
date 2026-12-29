// The guard's hook entry: run for the coordinator's own session alone, one a clone, and wired into the settings at both events.

use std::path::{Path, PathBuf};

use serde_json::{json, Value};

use super::{cli, written};
use karo_lane::lane_wake::watchdog::guard::{AGAIN_KNOB, DOWN_KNOB, LAST_S, LOCK, LOG, POLL_KNOB};
use karo_lane_facts::agent::testkit;
use karo_os::session::PROC_ENV;
use karo_os::tempdir::TempDir;
use karo_text::names::lane_dir;

// A clone whose coordinator's tree is its own directory, the guard's bounds a moment, and the hook's input there.
fn world(tag: &str) -> (TempDir, PathBuf, Value) {
    let dir = TempDir::new(&format!("guard-watchdog-guard-{tag}"));
    let coord = dir.path().join("c");
    std::fs::create_dir_all(coord.join(".git")).unwrap();
    let pool =
        json!({"trees": [{"tree": coord, "feature": "", "tasks": ["coordinator"], "since": ""}]});
    std::fs::write(coord.join(".git/builder-pool.json"), pool.to_string()).unwrap();
    std::fs::write(dir.path().join("t.jsonl"), "{}").unwrap();
    for (knob, s) in [(POLL_KNOB, "0.02"), (DOWN_KNOB, "0.05"), (AGAIN_KNOB, "0")] {
        karo_text::env::set(knob, s);
    }
    let input = json!({"hook_event_name": "Stop", "session_id": "s1", "cwd": coord, "transcript_path": dir.path().join("t.jsonl")});
    (dir, coord.join(".git"), input)
}

// Asserts COORDINATOR_KEPT_AWAKE.watchdog_guarded.
#[test]
fn it_wakes_the_session_where_no_watchdog_runs_and_a_second_is_refused_by_the_lock() {
    let (_dir, common, mut input) = world("one");
    let _hook = testkit::hook(false);
    // the session's own process, which the guard looks at each time, stands in for it
    let woke = cli(&input.to_string());
    assert_eq!(woke.code, 2, "{woke:?}");
    assert!(woke
        .stderr
        .starts_with("watchdog-guard: NO WATCHDOG RUNS since "));
    let _held = karo_os::tool::flock_within(&lane_dir(&common).join(LOCK), 5.0)
        .unwrap()
        .unwrap();
    let second = cli(&input.to_string());
    assert_eq!((second.code, second.stderr.as_str()), (0, ""));
    // a session's start waits past the running one's next look, and no longer
    karo_text::env::set(POLL_KNOB, "-4.9");
    input["hook_event_name"] = json!("SessionStart");
    assert_eq!(cli(&input.to_string()).code, 0);
}

// Asserts COORDINATOR_KEPT_AWAKE.watchdog_guarded.
// Asserts COORDINATOR_KEPT_AWAKE.coordinator_alone.
#[test]
fn nothing_runs_for_another_session_or_once_its_own_has_ended() {
    let (dir, common, input) = world("other");
    let mut agent = input.clone();
    agent["agent_id"] = json!("a1");
    let mut elsewhere = input.clone();
    elsewhere["cwd"] = json!(dir.path());
    for i in [agent, elsewhere, json!({})] {
        assert_eq!(cli(&i.to_string()).code, 0);
    }
    let child = testkit::hook(true);
    assert_eq!(cli(&input.to_string()).code, 0);
    drop(child);
    assert!(!lane_dir(&common).join(LOCK).exists());
    // its session's process gone: it lets the lock go and says nothing
    let hook = testkit::hook(false);
    let proc = PathBuf::from(hook.var(PROC_ENV).unwrap());
    let own =
        std::fs::read_to_string(proc.join(std::process::id().to_string()).join("stat")).unwrap();
    let session = own.split_whitespace().nth(3).unwrap();
    karo_text::env::set(DOWN_KNOB, "60");
    let ended = std::thread::scope(|s| {
        s.spawn(|| {
            std::thread::sleep(std::time::Duration::from_millis(300));
            std::fs::remove_dir_all(proc.join(session)).unwrap();
        });
        cli(&input.to_string())
    });
    assert_eq!((ended.code, ended.stderr.as_str()), (0, ""));
    assert!(!lane_dir(&common).join(LOG).exists());
    assert_eq!(written("/no/such/file"), None);
}

// Asserts COORDINATOR_KEPT_AWAKE.watchdog_guarded.
#[test]
fn a_session_s_start_and_each_stop_run_it_with_async_rewake() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../.claude/settings.json");
    let settings: Value = serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
    for event in ["SessionStart", "Stop"] {
        let entries = settings["hooks"][event]
            .as_array()
            .cloned()
            .unwrap_or_default();
        let ours = entries
            .iter()
            .flat_map(|e| e["hooks"].as_array().cloned().unwrap_or_default())
            .find(|h| {
                h["command"]
                    .as_str()
                    .is_some_and(|c| c.ends_with("karo-hook WatchdogGuard"))
            });
        let ours = ours.unwrap();
        assert_eq!(ours["asyncRewake"], true, "{event}");
        // the guard's last hour comes before the harness ends it
        assert!(ours["timeout"].as_f64().unwrap() >= LAST_S + 3600.0);
    }
}
