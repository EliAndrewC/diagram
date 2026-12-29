// The reader alone, on transcripts written here (the context-cap guard's own tests drive it through the hook).

use std::io::Cursor;
use std::path::PathBuf;

use serde_json::json;

use super::{
    brief, builder_transcript, call_of, context, context_of, headless, own_transcript,
    past_ceiling, usage_of, Call,
};
use karo_os::tempdir::TempDir;

// An assistant row of one model call whose context is `tokens`.
fn call(tokens: u64) -> String {
    json!({"type": "assistant", "message": {"id": "msg_x", "usage": {
        "input_tokens": 2, "cache_read_input_tokens": tokens - 102, "cache_creation_input_tokens": 100, "output_tokens": 50}}})
    .to_string()
}

#[test]
fn a_builders_transcript_is_beside_the_sessions() {
    // Asserts BUILDER_CONTEXT_CAP.own_iteration.
    assert_eq!(
        own_transcript("/p/sess.jsonl", "a1"),
        Some(PathBuf::from("/p/sess/subagents/agent-a1.jsonl"))
    );
    assert_eq!(own_transcript("/p/sess.json", "a1"), None);
}

#[test]
fn the_context_is_the_last_assistant_rows_usage() {
    // Asserts BUILDER_CONTEXT_CAP.own_iteration.
    let d = TempDir::new("context");
    let own = d.path().join("t.jsonl");
    std::fs::write(&own, format!("{}\n{}\n", call(100_000), call(350_000))).unwrap();
    assert_eq!(context(&own), Some(350_000));
    // a later user row carries a child's usage, a synthetic row of zero is no call, bad JSON is skipped
    let child = json!({"type": "user", "message": {"usage": {"input_tokens": 900_000}}});
    let synthetic = json!({"type": "assistant", "message": {"usage": {"input_tokens": 0}}});
    std::fs::write(
        &own,
        format!(
            "{}\n{child}\n{synthetic}\n\"x\"\n{{\"usage\" not json\n",
            call(120_000)
        ),
    )
    .unwrap();
    assert_eq!(context(&own), Some(120_000));
    // a last row longer than a read step, with no trailing newline
    let big = json!({"type": "assistant", "pad": "p".repeat(200_000), "message": {"usage": {"input_tokens": 400_000}}});
    std::fs::write(&own, format!("{}\n{big}", call(5_000))).unwrap();
    assert_eq!(context(&own), Some(400_000));
    // none at all, no file
    std::fs::write(&own, "{\"type\": \"user\"}\n").unwrap();
    assert_eq!(context(&own), None);
    assert_eq!(context(&d.path().join("nothing.jsonl")), None);
    assert_eq!(usage_of(b"{\"type\": \"assistant\"}"), None);
}

// A call is read as deep as the read may go and no deeper, a row longer than many steps between it and the end.
#[test]
fn a_call_deeper_than_the_tail_is_none_the_guard_can_see() {
    // Asserts BUILDER_CONTEXT_CAP.own_iteration.
    let text = format!("{}\n{}\n", call(500_000), "x".repeat(300));
    let deep = |most: usize| context_of(Cursor::new(text.as_bytes()), 8, most as u64);
    assert_eq!(deep(text.len()), Some(500_000));
    assert_eq!(deep(310), None);
}

// The usage of a real row that carries an advisor call, its counts alone. The top level sums the builder's own two `message` iterations,
// 149,686 before the call and 151,198 after it, to 300,884; the `advisor_message` iteration's 140,114 is in neither.
fn advisor_row() -> serde_json::Value {
    json!({"type": "assistant", "message": {"id": "msg_a", "usage": {
        "input_tokens": 4, "cache_creation_input_tokens": 3045, "cache_read_input_tokens": 297_835, "output_tokens": 982,
        "server_tool_use": {"web_search_requests": 0, "web_fetch_requests": 0},
        "iterations": [
            {"input_tokens": 2, "output_tokens": 226, "cache_read_input_tokens": 148_151, "cache_creation_input_tokens": 1533,
             "type": "message"},
            {"input_tokens": 140_114, "output_tokens": 10489, "cache_read_input_tokens": 0, "cache_creation_input_tokens": 0,
             "type": "advisor_message", "model": "claude-fable-5-2"},
            {"input_tokens": 2, "output_tokens": 756, "cache_read_input_tokens": 149_684, "cache_creation_input_tokens": 1512,
             "type": "message"}]}}})
}

// A row that carries an advisor call is read as the builder's own last iteration, 151,198, and not as the top level's 300,884, which would
// refuse a builder at half the cap. A row with no `iterations`, with none of type `message`, or with a last own iteration of zero is read
// at its top level. The call's cost (`call_of`, the event log's `tok`) stays the top level's.
#[test]
fn an_advisor_rows_context_is_the_builders_own_last_iteration() {
    // Asserts BUILDER_CONTEXT_CAP.own_iteration.
    let adv = advisor_row().to_string();
    assert_eq!(usage_of(adv.as_bytes()), Some(151_198));
    let d = TempDir::new("context-advisor");
    let own = d.path().join("t.jsonl");
    std::fs::write(&own, format!("{}\n{adv}\n", call(140_000))).unwrap();
    assert_eq!(context(&own), Some(151_198));
    // two own iterations and no advisor: the last
    let two = json!({"type": "assistant", "message": {"usage": {"input_tokens": 9, "iterations": [
        {"type": "message", "input_tokens": 3}, {"type": "message", "input_tokens": 6}]}}});
    assert_eq!(usage_of(two.to_string().as_bytes()), Some(6));
    // no own iteration, an own iteration of zero, an `iterations` that is no list: the top level
    for its in [
        json!([{"type": "advisor_message", "input_tokens": 7}]),
        json!([{"type": "message", "input_tokens": 0}]),
        json!("x"),
    ] {
        let row = json!({"type": "assistant", "message": {"usage": {"input_tokens": 5, "iterations": its}}});
        assert_eq!(usage_of(row.to_string().as_bytes()), Some(5));
    }
    // the cost is the top level's, both own iterations billed
    let c = call_of(adv.as_bytes()).unwrap();
    assert_eq!(c.input + c.cached + c.created, 300_884);
}

#[test]
fn a_call_is_its_ids_and_its_four_counts() {
    assert_eq!(
        call_of(call(1_000).as_bytes()),
        Some(Call {
            id: "msg_x".into(),
            input: 2,
            cached: 898,
            created: 100,
            out: 50
        })
    );
    assert_eq!(
        call_of(b"{\"type\": \"assistant\", \"message\": {}, \"usage\": 1}"),
        None
    );
    assert_eq!(call_of(b"no usage here"), None);
}

// A builder's brief is the text of its transcript's first row, a string or the first text block of a list; empty where the file will not
// read.
#[test]
fn a_brief_is_the_first_rows_text() {
    // Asserts BUILDER_CONTEXT_CAP.stop_point_split.
    let d = TempDir::new("context-brief");
    let own = d.path().join("t.jsonl");
    assert_eq!(brief(&own), "");
    let text = json!({"message": {"content": "STOP POINT here"}}).to_string();
    std::fs::write(&own, format!("{text}\n{}\n", call(1_000))).unwrap();
    assert_eq!(brief(&own), "STOP POINT here");
    let blocks =
        json!({"message": {"content": [{"type": "image"}, {"type": "text", "text": "the brief"}]}})
            .to_string();
    std::fs::write(&own, format!("{blocks}\n")).unwrap();
    assert_eq!(brief(&own), "the brief");
    std::fs::write(&own, "not json\n").unwrap();
    assert_eq!(brief(&own), "");
}

// A headless session's transcript (`claude -p`) opens with rows that carry no `message` (the session's owner, the queue's operations): its
// brief is the first row that carries one.
#[test]
fn a_headless_transcripts_brief_is_its_first_message_row() {
    // Asserts BUILDER_CONTEXT_CAP.builders_only.
    let d = TempDir::new("context-brief-headless");
    let own = d.path().join("t.jsonl");
    let rows = [
        json!({"type": "session-owner", "sessionId": "s"}),
        json!({"type": "queue-operation", "operation": "enqueue"}),
        json!({"type": "user", "message": {"content": "BUILDER-BRIEF here"}}),
        json!({"type": "assistant", "message": {"content": [{"type": "text", "text": "later"}]}}),
    ];
    let text: String = rows.iter().map(|r| r.to_string() + "\n").collect();
    std::fs::write(&own, text).unwrap();
    assert_eq!(brief(&own), "BUILDER-BRIEF here");
    // a first message row with no text is no brief: later rows are never read as one
    let rows = [
        json!({"type": "user", "message": {"content": [{"type": "image"}]}}),
        json!({"type": "user", "message": {"content": "later"}}),
    ];
    let text: String = rows.iter().map(|r| r.to_string() + "\n").collect();
    std::fs::write(&own, text).unwrap();
    assert_eq!(brief(&own), "");
}

// The builder behind a call: for a subagent, its id and its own transcript; for a session the lane's runner started (`lane`) with no
// `agent_id`, its session id and the session's transcript, only where its first prompt holds a `BUILDER-BRIEF` marker.
#[test]
fn a_headless_lane_builder_is_known_by_its_marker_and_its_first_prompt() {
    // Asserts BUILDER_CONTEXT_CAP.builders_only.
    let d = TempDir::new("context-headless");
    let own = d.path().join("s.jsonl");
    let marker = "BUILDER-BRIEF 468 T92 KIND=fixup JOBS=1 TREE=/pool/b1";
    let row = |text: &str| json!({"type": "user", "message": {"content": text}}).to_string() + "\n";
    std::fs::write(&own, row(&format!("{marker}\nSTOP POINT (fixup): x"))).unwrap();
    let input = json!({"session_id": "9dc7a22a-f5b1", "transcript_path": own});
    let want = Some(("9dc7a22a-f5b1".to_owned(), own.clone()));
    assert_eq!(headless(&input, true), want);
    assert_eq!(builder_transcript(&input, true), want);
    // not the runner's: the main session; a subagent's call is its own
    assert_eq!(headless(&input, false), None);
    assert_eq!(builder_transcript(&input, false), None);
    let mut sub = input.clone();
    sub["agent_id"] = json!("a1");
    assert_eq!(headless(&sub, true), None);
    assert_eq!(
        builder_transcript(&sub, true),
        Some(("a1".to_owned(), d.path().join("s/subagents/agent-a1.jsonl")))
    );
    // the runner's tier-cycle agent: no marker in its first prompt
    std::fs::write(&own, row("Run the tier review of lane-9")).unwrap();
    assert_eq!(headless(&input, true), None);
    // no session id, no transcript
    std::fs::write(&own, row(marker)).unwrap();
    assert_eq!(headless(&json!({"transcript_path": own}), true), None);
    assert_eq!(headless(&json!({"session_id": "s"}), true), None);
}

// Would catch the main session, or a builder still in its band, read as one that may run nothing.
#[test]
fn only_a_headless_builder_past_the_ceiling_is_past_it() {
    // Asserts BUILDER_CONTEXT_CAP.wrap_up_band.
    let d = TempDir::new("context-ceiling");
    let own = d.path().join("s.jsonl");
    let input = json!({"session_id": "s", "transcript_path": own});
    let at = |prompt: &str, tokens: u64| {
        let first = json!({"type": "user", "message": {"content": prompt}});
        std::fs::write(&own, format!("{first}\n{}\n", call(tokens))).unwrap();
    };
    let marker = "BUILDER-BRIEF 468 T92 KIND=fix JOBS=1 TREE=/pool/b1";
    at(marker, 340_001);
    assert!(past_ceiling(&input, true, 300_000));
    assert!(!past_ceiling(&input, false, 300_000));
    // a cap set higher moves the ceiling with it
    assert!(!past_ceiling(&input, true, 400_000));
    at(marker, 340_000);
    assert!(!past_ceiling(&input, true, 300_000));
    at("a prompt of the main session", 900_000);
    assert!(!past_ceiling(&input, true, 300_000));
}
