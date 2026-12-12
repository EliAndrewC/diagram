//! 477 T417: the builders active are the held builders' trees whose holder wrote an event-log line within `LIVE_S` - in its own
//! feature's file, or in any for a repair's tree; a stale line, another feature's, a file not written lately and a torn line count
//! for none.

use std::path::Path;
use std::time::{Duration, SystemTime};

use l7r_gate_core::ci::fixtures::{put, repo};
use serde_json::json;

use super::super::active::{count, LIVE_S, TAIL};

/// `secs` before now as the event log stamps it (`2026-12-12T20:11:03.516Z`), asked of `date`.
fn stamp(secs: u64) -> String {
    let at = SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .unwrap()
        .as_secs()
        - secs;
    let done = std::process::Command::new("date")
        .args(["-u", "-d", &format!("@{at}"), "+%Y-%m-%dT%H:%M:%S.000Z"])
        .output()
        .unwrap();
    String::from_utf8_lossy(&done.stdout).trim().to_owned()
}

/// A tool call's line of `task`, `secs` ago.
fn line(task: &str, secs: u64) -> String {
    json!({"t": stamp(secs), "ev": "PreToolUse", "tool": "Bash", "task": task}).to_string() + "\n"
}

/// The event log's file `name` under the repository's git directory, holding `text`.
fn events(root: &Path, name: &str, text: &str) {
    put(root, &format!(".git/l7r-events/{name}"), text);
}

fn now(root: &Path) -> usize {
    count(&root.join(".git"), SystemTime::now())
}

#[test]
fn a_held_tree_is_active_only_where_its_task_wrote_a_recent_line_in_its_feature_s_file() {
    let dir = repo("lane-segment-active");
    let root = dir.path();
    // no tree held: none, whatever the log holds
    events(root, "470-x.jsonl", &line("T1", 5));
    assert_eq!(now(root), 0);
    super::pool(root, "HEAD");
    // 470 T1 wrote a line 5 s ago; 468 T2 none
    assert_eq!(now(root), 1);
    // 468 T2's line in another feature's file, a line with no task, a torn line and a file not of the log count for nothing
    let stale = LIVE_S + 60;
    events(
        root,
        "471-y.jsonl",
        &format!(
            "{}{{\"t\":\"x\",\n{}",
            line("T2", 5),
            json!({"t": stamp(5), "ev": "Stop"})
        ),
    );
    events(root, "468-z.txt", &line("T2", 5));
    assert_eq!(now(root), 1);
    // 468 T2's own line, but older than LIVE_S
    events(root, "468-z.jsonl", &line("T2", stale));
    assert_eq!(now(root), 1);
    // and a recent one after it
    events(
        root,
        "468-z.jsonl",
        &format!("{}{}", line("T2", stale), line("T2", 30)),
    );
    assert_eq!(now(root), 2);
    // a file last written before the window is not opened, its lines whatever they say
    let old = SystemTime::now() - Duration::from_secs(LIVE_S * 2);
    let f = std::fs::File::options()
        .write(true)
        .open(root.join(".git/l7r-events/468-z.jsonl"))
        .unwrap();
    f.set_modified(old).unwrap();
    assert_eq!(now(root), 1);
}

#[test]
fn a_repair_s_tree_is_active_by_its_task_s_line_in_any_feature_s_file() {
    let dir = repo("lane-segment-active-repair");
    let root = dir.path();
    let registry = json!({"trees": [
        {"tree": format!("{}/b1", root.display()), "feature": "main", "tasks": ["r5"], "since": "x"},
    ]});
    put(root, ".git/builder-pool.json", &format!("{registry:#}"));
    assert_eq!(now(root), 0);
    events(root, "477-lane.jsonl", &line("r5", 5));
    assert_eq!(now(root), 1);
}

#[test]
fn only_the_end_of_a_long_file_is_read_its_first_cut_line_dropped() {
    let dir = repo("lane-segment-active-tail");
    let root = dir.path();
    super::pool(root, "HEAD");
    // the recent line first, then more than TAIL bytes of other lines: the read starts past it
    let pad = line("T9", 5);
    let mut text = line("T1", 5);
    while u64::try_from(text.len()).unwrap() <= TAIL + 10 {
        text.push_str(&pad);
    }
    events(root, "470-x.jsonl", &text);
    assert_eq!(now(root), 0);
    // the recent line last: read
    text.push_str(&line("T1", 5));
    events(root, "470-x.jsonl", &text);
    assert_eq!(now(root), 1);
}
