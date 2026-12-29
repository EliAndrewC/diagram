// Where a dispatch's transcript is found: the file it names first, else one listing for the whole run.

use serde_json::json;

use super::Transcripts;
use karo_gate_core::ci::fixtures::put;

#[test]
fn the_file_a_dispatch_names_is_opened_and_nothing_is_listed() {
    let root = karo_gate_core::checks::scratch("transcripts-named");
    put(&root, "h/p/s/subagents/agent-a1.jsonl", "listed");
    put(&root, "elsewhere/agent-a1.jsonl", "named");
    let at = Transcripts::new(&root.join("h"));
    let named = root.join("elsewhere/agent-a1.jsonl");
    let v = json!({"aid": "a1", "transcript": named.to_string_lossy()});
    assert_eq!(at.of(&v), Some(named));
    assert!(at.index.get().is_none());
    // a named file that is gone falls back to the listing
    let gone = json!({"aid": "a1", "transcript": "/no/such/agent-a1.jsonl"});
    assert_eq!(
        at.of(&gone),
        Some(root.join("h/p/s/subagents/agent-a1.jsonl"))
    );
}

#[test]
fn the_sessions_are_listed_once_for_every_dispatch_that_names_no_file() {
    let root = karo_gate_core::checks::scratch("transcripts-once");
    put(&root, "h/p/s/subagents/agent-a1.jsonl", "");
    put(&root, "h/p/s/subagents/agent-a1.meta.json", "");
    put(&root, "h/p/s/subagents/workflows/wf_1/agent-w1.jsonl", "");
    put(&root, "h/p/t/subagents/agent-7.jsonl", "");
    let at = Transcripts::new(&root.join("h"));
    assert_eq!(at.of(&json!({"check": "plan-review"})), None);
    assert_eq!(at.of(&json!({"aid": null})), None);
    assert!(at.index.get().is_none());
    let found = |v| {
        at.of(&v)
            .map(|p| p.strip_prefix(root.join("h")).unwrap().to_path_buf())
    };
    assert_eq!(
        found(json!({"aid": "w1"})),
        Some("p/s/subagents/workflows/wf_1/agent-w1.jsonl".into())
    );
    assert_eq!(
        found(json!({"aid": 7})),
        Some("p/t/subagents/agent-7.jsonl".into())
    );
    assert_eq!(found(json!({"aid": "none"})), None);
    // the listing stands for the run: the directory gone, a dispatch asked after is answered from it
    std::fs::remove_dir_all(root.join("h")).unwrap();
    assert_eq!(
        found(json!({"aid": "a1"})),
        Some("p/s/subagents/agent-a1.jsonl".into())
    );
}
