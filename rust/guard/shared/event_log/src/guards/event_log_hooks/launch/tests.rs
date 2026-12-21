use std::path::Path;
use std::time::{Duration, SystemTime};

use serde_json::json;

use super::{launch_line, FRESH_SECS, TAIL_BYTES};

fn line(ev: &str, id: &str) -> String {
    json!({"ev": ev, "id": id, "tool": "Bash"}).to_string() + "\n"
}

fn write(dir: &Path, name: &str, text: &str) {
    std::fs::write(dir.join(name), text).unwrap();
}

fn found(dir: &Path, id: &str, now: SystemTime) -> Option<(String, String)> {
    let (log, e) = launch_line(dir, id, now)?;
    let name = log.file_name().unwrap().to_string_lossy().into_owned();
    Some((name, e["ev"].as_str().unwrap().to_owned()))
}

// The start is taken over the end, in the log that holds it; a log holding only the end gives the end; a line naming the id only
// within another field, or not parsing, is no launch; no log holding it, none.
#[test]
fn the_launch_is_its_start_else_its_end_in_the_log_that_holds_it() {
    let d = l7r_base::tempdir::TempDir::new("launch-start");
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

// A launch before the last TAIL_BYTES of its log is found by the whole read; the line the tail cuts is not read as one.
#[test]
fn a_launch_past_the_tail_is_found_by_the_whole_read() {
    let d = l7r_base::tempdir::TempDir::new("launch-tail");
    let filler = line("PreToolUse", "toolu_fill");
    let n = usize::try_from(TAIL_BYTES).unwrap() / filler.len() + 2;
    let text = line("PreToolUse", "toolu_old") + &filler.repeat(n);
    write(d.path(), "501-a.jsonl", &text);
    std::fs::create_dir(d.join("unreadable.jsonl")).unwrap();
    assert_eq!(
        found(d.path(), "toolu_old", SystemTime::now()),
        Some(("501-a.jsonl".into(), "PreToolUse".into()))
    );
}

// A log not written within FRESH_SECS holds no launch the notice can end, and
// is not read.
#[test]
fn a_log_not_written_lately_is_passed_over() {
    let d = l7r_base::tempdir::TempDir::new("launch-fresh");
    write(d.path(), "444-old.jsonl", &line("PreToolUse", "toolu_a"));
    let later = SystemTime::now() + Duration::from_secs(FRESH_SECS + 60);
    assert_eq!(found(d.path(), "toolu_a", later), None);
    let soon = SystemTime::now() + Duration::from_secs(FRESH_SECS - 60);
    assert!(found(d.path(), "toolu_a", soon).is_some());
}
