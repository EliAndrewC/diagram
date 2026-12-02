//! A fix-up whose batch the lane ended (468 T62): read from the repairs, the lane's log and the pool's log.

use l7r_gate_core::ci::fixtures::{put, repo};
use serde_json::{json, Value};

use super::{batch_ended, commits, of_commit};

fn jsonl(lines: &[Value]) -> String {
    lines.iter().map(|l| l.to_string() + "\n").collect()
}

#[test]
fn a_fix_up_is_ended_with_its_batch_landed_or_stopped_and_read_by_its_commits() {
    let dir = repo("ended-fixup");
    let common = dir.join(".git");
    assert_eq!(batch_ended(&common, "r1"), None);
    put(
        &common,
        "l7r-lane/repairs.jsonl",
        &jsonl(&[
            json!({"repair": "r1", "kind": "fixup", "batch": "lane-1"}),
            json!({"repair": "r2", "kind": "fixup", "batch": "lane-2"}),
            json!({"repair": "r3", "kind": "fixup", "batch": "lane-3"}),
            json!({"repair": "r4", "kind": "fix", "batch": "lane-1"}),
            json!({"repair": "r5", "kind": "fixup"}),
        ]),
    );
    put(
        &common,
        "l7r-lane/lane.jsonl",
        &jsonl(&[
            json!({"event": "fixup", "batch": "lane-1", "repair": "r1"}),
            json!({"event": "fixup", "batch": "lane-2", "repair": "r2"}),
            json!({"event": "fixup", "batch": "lane-3", "repair": "r3"}),
            json!({"event": "landed", "batch": "lane-1", "ended": {"why": "superseded"}}),
            json!({"event": "stop", "batch": "lane-2"}),
            json!({"event": "landed", "batch": "lane-9"}),
        ]),
    );
    assert_eq!(batch_ended(&common, "r1").as_deref(), Some("lane-1"));
    assert_eq!(batch_ended(&common, "r2").as_deref(), Some("lane-2"));
    // still awaiting its fix-up; not a fix-up; no batch named
    assert_eq!(batch_ended(&common, "r3"), None);
    assert_eq!(batch_ended(&common, "r4"), None);
    assert_eq!(batch_ended(&common, "r5"), None);
    put(
        &common,
        "builder-pool.log",
        &jsonl(&[
            json!({"event": "brief", "commit": "aaa", "repair_of": "r1"}),
            json!({"event": "done", "commit": "bbb", "repair_of": "r1"}),
            json!({"event": "done", "commit": "ccc", "repair_of": "r3"}),
            json!({"event": "done", "commit": "bbb", "repair_of": "r1"}),
            json!({"event": "done", "commit": "ddd"}),
            json!({"event": "done", "commit": "eee", "repair_of": "r1"}),
        ]),
    );
    assert_eq!(commits(&common, "r1"), ["bbb", "eee"]);
    assert!(commits(&common, "r9").is_empty());
    assert_eq!(
        of_commit(&common, "bbb"),
        Some(("r1".to_owned(), "lane-1".to_owned()))
    );
    for open in ["aaa", "ccc", "ddd", "zzz"] {
        assert_eq!(of_commit(&common, open), None, "{open}");
    }
}
