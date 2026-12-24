// A session's in-process builder's lines carry the tree its `BUILDER-BRIEF` named (`tree`), so the status line's count of active
// builders (the `lane` crate's `segment/active.rs`) holds it between its make runs, whatever task or file its lines are filed under.

use serde_json::{json, Value};

use super::super::append;
use super::{clone, last_line, none, session_files};

const SID: &str = "s-492";

// The `tree` the line `append` wrote for `p` carries.
fn tree_on(d: &std::path::Path, p: &Value) -> Value {
    let log = append(p, "2026-12-20T17:00:00.000Z", d, &none).unwrap();
    last_line(&log).get("tree").cloned().unwrap_or(Value::Null)
}

// Asserts HOOK_EVENTS_LOGGED.line_fields.
#[test]
fn a_builder_s_lines_carry_the_tree_its_brief_named() {
    let d = clone("tree");
    let cwd = d.to_string_lossy().into_owned();
    let transcript = session_files(
        &d,
        "abuild",
        r#"{"agentType":"builder","description":"492 T02 builder","toolUseId":"tu-b"}"#,
    );
    session_files(
        &d,
        "areview",
        r#"{"agentType":"spec-fidelity","description":"Plan review 492 T02","toolUseId":"tu-r"}"#,
    );
    session_files(
        &d,
        "aother",
        r#"{"agentType":"builder","description":"492 T03 builder","toolUseId":"tu-o"}"#,
    );
    session_files(
        &d,
        "anocall",
        r#"{"agentType":"builder","description":"x"}"#,
    );
    let dispatch = |id: &str, prompt: &str| {
        json!({"hook_event_name": "PreToolUse", "cwd": cwd, "session_id": SID, "transcript_path": transcript,
            "tool_name": "Agent", "tool_use_id": id,
            "tool_input": {"subagent_type": "builder", "description": "492 T02 builder", "prompt": prompt}})
    };
    let read = |by: Option<&str>| {
        let mut p = json!({"hook_event_name": "PreToolUse", "cwd": cwd, "session_id": SID, "transcript_path": transcript,
            "tool_name": "Read", "tool_use_id": "tu-x", "tool_input": {"file_path": "/x"}});
        if let Some(a) = by {
            p["agent_id"] = json!(a);
        }
        p
    };
    // the builder's dispatch: its own line carries no tree, the main session's
    let brief = "BUILDER-BRIEF 492 T02 KIND=fix JOBS=1 TREE=/diagram/.worktrees/b3\nBlocks: none";
    assert_eq!(tree_on(&d, &dispatch("tu-b", brief)), Value::Null);
    assert_eq!(
        tree_on(&d, &read(Some("abuild"))),
        json!("/diagram/.worktrees/b3")
    );
    // a review's brief and a brief whose marker is not its first line keep none
    tree_on(
        &d,
        &dispatch(
            "tu-r",
            "Plan review of 492 T02\nTREE=/diagram/.worktrees/b3",
        ),
    );
    assert_eq!(tree_on(&d, &read(Some("areview"))), Value::Null);
    tree_on(
        &d,
        &dispatch(
            "tu-o",
            "Do this.\nBUILDER-BRIEF 492 T03 TREE=/diagram/.worktrees/b4",
        ),
    );
    assert_eq!(tree_on(&d, &read(Some("aother"))), Value::Null);
    // nor a relative tree, nor a marker with no tree
    tree_on(&d, &dispatch("tu-o", "BUILDER-BRIEF 492 T03 TREE=b4"));
    assert_eq!(tree_on(&d, &read(Some("aother"))), Value::Null);
    tree_on(&d, &dispatch("tu-o", "BUILDER-BRIEF 492 T03 KIND=fix"));
    assert_eq!(tree_on(&d, &read(Some("aother"))), Value::Null);
    // the main session's own line, an agent whose meta file names no call and one with no meta file carry none
    assert_eq!(tree_on(&d, &read(None)), Value::Null);
    assert_eq!(tree_on(&d, &read(Some("anocall"))), Value::Null);
    assert_eq!(tree_on(&d, &read(Some("amissing"))), Value::Null);
    // a call id that is not a plain name keeps nothing
    let side = d.join(".git").join("l7r-events-dispatches");
    tree_on(&d, &dispatch("../tu", brief));
    assert!(!side.join("tu").exists());
    // an empty kept tree is none
    let kept = side.join(format!("{SID}.trees")).join("tu-b");
    assert!(kept.is_file(), "{}", kept.display());
    std::fs::write(&kept, "\n").unwrap();
    assert_eq!(tree_on(&d, &read(Some("abuild"))), Value::Null);
}
