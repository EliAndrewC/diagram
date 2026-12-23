// What a dispatch's launch and return note for its later readers (502 T83): where its transcript is, and the files its reply edits.

use std::path::Path;

use serde_json::{json, Value};

use super::handle;
use crate::checks::{load, save};
use l7r_base::testkit::clone_at;

const PAGE: &str = "research/questions/0105-x.html";
const SOURCE: &str = "research/sources/010-w.html";

fn edit(path: &str) -> String {
    format!("EDIT {path}\n<<<\na\n===\nb\n>>>\n")
}

fn row(root: &Path, tid: &str) -> Value {
    load(&root.join(".git/checks-open.json"))["dispatches"][tid].clone()
}

fn returned(root: &Path, aid: &str, at: &str, reply: &str) {
    let payload = json!({"cwd": root, "agent_id": aid, "agent_type": "source-reader", "agent_transcript_path": at,
        "last_assistant_message": reply});
    assert_eq!(handle("returned", &payload, Some(1001.0)), "");
}

fn launched(root: &Path, tid: &str, aid: &str, session: &str) {
    let payload = json!({"cwd": root, "tool_name": "Agent", "tool_use_id": tid, "transcript_path": session, "tool_input": {},
        "tool_response": {"status": "async_launched", "agentId": aid}});
    assert_eq!(handle("launched", &payload, Some(1000.0)), "");
}

#[test]
fn a_dispatch_notes_its_transcript_at_launch_and_at_return_and_the_files_its_reply_edits() {
    l7r_base::log::quiet();
    let root = clone_at("placed");
    let pending =
        json!({"check": "source-reader", "subjects": ["q:0105"], "state": "pending", "t": 999.0});
    let mut old = pending.clone();
    old["aid"] = json!("ag9");
    old["reply"] = json!("/kept/before.md");
    let state = json!({"dispatches": {"t1": pending, "t2": pending, "t9": old}});
    save(&root.join(".git/checks-open.json"), &state).unwrap();
    launched(&root, "t1", "ag1", "/p/s.jsonl");
    launched(&root, "t2", "ag2", "");
    assert_eq!(
        row(&root, "t1")["transcript"],
        json!("/p/s/subagents/agent-ag1.jsonl")
    );
    assert!(row(&root, "t2").get("transcript").is_none());
    let reply = format!("{}{}{}", edit(PAGE), edit(SOURCE), edit(PAGE));
    returned(&root, "ag1", "/p/s/subagents/agent-ag1.jsonl", &reply);
    returned(&root, "ag2", "/q/subagents/agent-ag2.jsonl", "0 findings");
    // the source's page is noted though the dispatch's subject is the question
    assert_eq!(row(&root, "t1")["edited"], json!([PAGE, SOURCE]));
    assert_eq!(row(&root, "t2")["edited"], json!([]));
    assert_eq!(
        row(&root, "t2")["transcript"],
        json!("/q/subagents/agent-ag2.jsonl")
    );
    // a second return adds its files; a dispatch whose first reply was kept before the list was stays without one
    returned(&root, "ag2", "/q/subagents/agent-ag2.jsonl", &edit(PAGE));
    assert_eq!(row(&root, "t2")["edited"], json!([PAGE]));
    returned(&root, "ag9", "/r/subagents/agent-ag9.jsonl", &edit(PAGE));
    assert!(row(&root, "t9").get("edited").is_none());
    assert_eq!(
        row(&root, "t9")["transcript"],
        json!("/r/subagents/agent-ag9.jsonl")
    );
}
