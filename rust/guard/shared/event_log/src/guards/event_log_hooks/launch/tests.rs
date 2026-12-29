use std::path::Path;
use std::time::{Duration, SystemTime};

use serde_json::{json, Value};

use super::{file, keep, launch_line, FIRST_STEP, FRESH_SECS, TAIL_BYTES};

fn line(ev: &str, id: &str) -> String {
    json!({"ev": ev, "id": id, "tool": "Bash"}).to_string() + "\n"
}

fn write(dir: &Path, name: &str, text: &str) {
    std::fs::write(dir.join(name), text).unwrap();
}

fn found(dir: &Path, id: &str, now: SystemTime) -> Option<(String, String)> {
    let (log, e) = launch_line(dir, "s1", id, now)?;
    let name = log.file_name().unwrap().to_string_lossy().into_owned();
    Some((name, e["ev"].as_str().unwrap().to_owned()))
}

// The start is taken over the end, in the log that holds it; a log that holds only the end gives the end. A line that names the id
// only within another field, or that does not parse, is no launch.
#[test]
fn the_launch_is_its_start_else_its_end_in_the_log_that_holds_it() {
    let d = karo_os::tempdir::TempDir::new("launch-start");
    let nested = json!({"ev": "PreToolUse", "id": "other", "x": {"id": "toolu_a"}}).to_string();
    let a = format!(
        "{nested}\n{{\"id\":\"toolu_a\" broken\n{}{}",
        line("PostToolUse", "toolu_a"),
        line("PreToolUse", "toolu_a")
    );
    write(d.path(), "501-a.jsonl", &a);
    write(d.path(), "500-b.jsonl", &line("PostToolUse", "toolu_b"));
    write(d.path(), "notes.txt", &line("PreToolUse", "toolu_b"));
    let now = SystemTime::now();
    assert_eq!(
        found(d.path(), "toolu_a", now),
        Some(("501-a.jsonl".into(), "PreToolUse".into()))
    );
    assert_eq!(
        found(d.path(), "toolu_b", now),
        Some(("500-b.jsonl".into(), "PostToolUse".into()))
    );
    assert_eq!(found(d.path(), "toolu_c", now), None);
    assert_eq!(found(&d.join("absent"), "toolu_a", now), None);
}

// A launch that was not kept is searched for in the logs' ends alone: no log is read whole while a prompt waits.
#[test]
fn a_launch_not_kept_is_not_searched_past_the_tail() {
    let d = karo_os::tempdir::TempDir::new("launch-tail");
    write(d.path(), "501-a.jsonl", &far("toolu_old", TAIL_BYTES));
    std::fs::create_dir(d.join("unreadable.jsonl")).unwrap();
    assert_eq!(found(d.path(), "toolu_old", SystemTime::now()), None);
}

// The start of `id` with more than `bytes` of other lines after it.
fn far(id: &str, bytes: u64) -> String {
    let filler = line("PreToolUse", "toolu_fill");
    let n = usize::try_from(bytes).unwrap() / filler.len() + 2;
    line("PreToolUse", id) + &filler.repeat(n)
}

// The return of the call `id` of `tool`, answered `response`.
fn returned(tool: &str, id: &str, response: &Value) -> Value {
    json!({"hook_event_name": "PostToolUse", "session_id": "s1", "tool_name": tool, "tool_use_id": id, "tool_response": response})
}

// A kept launch is found in its own log however far back it stands and however long ago that log was written, which only the kept
// name can do. A log that lost the start, or is gone, leaves the search to find it.
#[test]
fn a_kept_launch_is_read_from_its_own_log() {
    let d = karo_os::tempdir::TempDir::new("launch-kept");
    let events = d.join("karo-events");
    std::fs::create_dir(&events).unwrap();
    let later = SystemTime::now() + Duration::from_secs(FRESH_SECS + 60);
    let bg = json!({"backgroundTaskId": "b1"});
    write(&events, "501-a.jsonl", &far("toolu_a", TAIL_BYTES));
    write(&events, "502-b.jsonl", &far("toolu_b", FIRST_STEP));
    let start = |log: &str| Some((log.to_owned(), "PreToolUse".to_owned()));
    for (id, log) in [("toolu_a", "501-a.jsonl"), ("toolu_b", "502-b.jsonl")] {
        assert_eq!(found(&events, id, later), None);
        keep(&events, &returned("Bash", id, &bg), &events.join(log));
        assert_eq!(found(&events, id, later), start(log));
    }
    write(&events, "502-b.jsonl", "");
    write(&events, "503-c.jsonl", &line("PreToolUse", "toolu_b"));
    assert_eq!(
        found(&events, "toolu_b", SystemTime::now()),
        start("503-c.jsonl")
    );
    std::fs::remove_file(events.join("502-b.jsonl")).unwrap();
    assert_eq!(
        found(&events, "toolu_b", SystemTime::now()),
        start("503-c.jsonl")
    );
}

// A launch is kept by its return alone, and of the calls that run in the background alone.
#[test]
fn only_a_background_runs_return_is_kept() {
    let d = karo_os::tempdir::TempDir::new("launch-keep");
    let events = d.join("karo-events");
    let log = events.join("501-a.jsonl");
    let none = json!({});
    let mut before = returned("Workflow", "t1", &none);
    before["hook_event_name"] = json!("PreToolUse");
    let mut nameless = returned("Workflow", "t2", &none);
    nameless["session_id"] = json!("");
    for payload in [before, nameless, returned("Bash", "t3", &none)] {
        keep(&events, &payload, &log);
    }
    let at = file(&events, "s1").unwrap();
    assert!(!at.exists());
    for tool in ["Agent", "Monitor", "Workflow"] {
        keep(&events, &returned(tool, tool, &none), &log);
    }
    let rows = std::fs::read_to_string(at).unwrap();
    assert_eq!(rows.lines().count(), 3);
    assert!(rows.starts_with("{\"id\":\"Agent\",\"log\":\"501-a.jsonl\"}"));
}

// A log not written within [`FRESH_SECS`] is not read.
#[test]
fn a_log_not_written_lately_is_passed_over() {
    let d = karo_os::tempdir::TempDir::new("launch-fresh");
    write(d.path(), "444-old.jsonl", &line("PreToolUse", "toolu_a"));
    let later = SystemTime::now() + Duration::from_secs(FRESH_SECS + 60);
    assert_eq!(found(d.path(), "toolu_a", later), None);
    let soon = SystemTime::now() + Duration::from_secs(FRESH_SECS - 60);
    assert!(found(d.path(), "toolu_a", soon).is_some());
}
