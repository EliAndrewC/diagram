// 477 T489: `make builder-status` said "No builder of an open task reads as running" while the session's r497 builder (477 T440,
// b4, `a10d640d6a839a86a`, its transcript moving to 14:48Z) was at work at ~14:25Z, so the session briefed a second builder into
// b4 (`aff2dc5c473173f2f`, briefed 14:26:53Z). The probe named only builders whose task it read as in progress, and a repair's
// task (T440, ticked onto develop) was none. Red on the old code: 1 of 1 (2026-12-13).

use serde_json::json;

use super::super::idle::Blind;
use super::super::{idle_check, status};
use super::{append, own, world};

// Agent `id`'s own transcript, last written `ago` seconds before now.
fn aged(tr: &std::path::Path, id: &str, ago: u64) {
    let file = tr
        .with_extension("")
        .join(format!("subagents/agent-{id}.jsonl"));
    let at = std::time::SystemTime::now() - std::time::Duration::from_secs(ago);
    std::fs::File::options()
        .append(true)
        .open(file)
        .unwrap()
        .set_modified(at)
        .unwrap();
}

// A builder's first record: its brief's marker in its prompt, as a pool builder's dispatch carries it.
fn briefed(tr: &std::path::Path, id: &str, marker: &str) {
    own(
        tr,
        id,
        &json!({"isSidechain": true, "agentId": id, "type": "user",
                "message": {"role": "user", "content": format!("AGENT_PREFIX_OK: one more\n{marker}\nBlocks: none")}})
        .to_string(),
    );
}

// Today's shape: a builder whose task the probe reads as no open task in progress, its transcript moving 30 s ago - named live,
// with its tree, and the probe never says nothing runs; one silent past the bound, and an agent with no marker, are not named so.
#[test]
fn a_live_builder_of_no_task_in_progress_is_named_with_its_tree() {
    let (_dir, c, tr) = world("live-status", "no");
    l7r_base::env::set("SET_DOWN_ROOT", &c);
    l7r_base::env::set("L7R_IDLE_CHECK_SECS", "0");
    let input = json!({"transcript_path": tr.to_string_lossy(), "cwd": c.to_string_lossy(), "session_id": "s-live",
                       "background_tasks": []});
    let _ = idle_check(&input);
    append(&tr, r#"{"toolUseResult": {"agentId": "ab4"}}"#);
    briefed(
        &tr,
        "ab4",
        "BUILDER-BRIEF 477 T440 KIND=fix JOBS=1 TREE=/w/b4",
    );
    aged(&tr, "ab4", 30);
    briefed(
        &tr,
        "aold",
        "BUILDER-BRIEF 477 T9 KIND=fix JOBS=1 TREE=/w/b2",
    );
    aged(&tr, "aold", 2_000);
    own(
        &tr,
        "anomark",
        r#"{"type":"user","message":{"content":"a review"}}"#,
    );
    let said = status(&input, &Blind);
    assert!(
        said.contains("- ab4 477 T440: live in /w/b4, its transcript moved 3"),
        "{said}"
    );
    assert!(
        !said.contains("aold") && !said.contains("anomark"),
        "{said}"
    );
    assert!(!said.contains("No builder"), "{said}");
    l7r_base::env::unset("L7R_IDLE_CHECK_SECS");
    l7r_base::env::unset("SET_DOWN_ROOT");
}
