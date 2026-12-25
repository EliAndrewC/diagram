// The line on a turn the GM did not start: which prompts say it, and that a turn says it once.

use serde_json::{json, Value};

use super::{note, LINE};
use crate::guards::escalation_hooks::judge;
use l7r_base::session::Session;
use l7r_base::tempdir::TempDir;
use l7r_hooks::protocol::{Answer, Event};

const NOTICE: &str = "<task-notification>\n<task-id>b1</task-id>";
const PEER: &str = "<cross-session-message from=\"u\">done</cross-session-message>";

fn ended() -> Value {
    json!({"type": "system", "subtype": "turn_duration"})
}

fn wrote() -> Value {
    json!({"type": "assistant", "message": {"content": [{"type": "text", "text": "Done."}]}})
}

fn opened(origin: &str) -> Value {
    json!({"type": "user", "origin": {"kind": origin}, "message": {"content": "words"}})
}

fn queued(origin: &str) -> Value {
    json!({"type": "attachment", "attachment": {"type": "queued_command", "origin": {"kind": origin}}})
}

// Whether the line is said at `prompt` over a transcript of `records`.
fn said(records: &[Value], prompt: &str) -> bool {
    let d = TempDir::new("escalation-unasked");
    let at = d.join("t.jsonl");
    let lines: Vec<String> = records.iter().map(Value::to_string).collect();
    std::fs::write(&at, lines.join("\n") + "\n").unwrap();
    note(prompt, &at.to_string_lossy()).is_some()
}

// Would catch a job's end, another session's message or the session's timer that says nothing, before the harness has written the prompt's
// record and after; and the line said to a prompt the GM typed.
// Asserts GM_ESCALATIONS_FILTERED.unasked_turn_quiet.
#[test]
fn a_turn_the_gm_did_not_start_says_it() {
    let hook = json!({"type": "attachment", "attachment": {"type": "hook_success"}});
    let summary = json!({"type": "system", "subtype": "away_summary"});
    let fired = json!({"type": "system", "subtype": "scheduled_task_fire"});
    let timed = json!({"type": "user", "scheduledTaskId": "f9", "message": {"content": "CHECK"}});
    // the record not yet written: the last turn's end stands last, or what the harness adds after it
    assert!(said(&[wrote(), ended()], NOTICE));
    assert!(said(&[wrote(), ended(), summary, hook], NOTICE));
    assert!(said(&[wrote(), ended()], PEER));
    assert!(said(&[wrote(), ended(), fired.clone()], "CHECK"));
    assert!(!said(&[wrote(), ended()], "Go on"));
    // the record written
    assert!(said(&[ended(), opened("task-notification")], NOTICE));
    assert!(said(&[ended(), opened("peer")], PEER));
    assert!(said(&[ended(), fired, timed], "CHECK"));
    assert!(!said(&[ended(), opened("human")], "Go on"));
}

// Would catch a notice that comes in the middle of a turn, the GM's or another, saying the line there; and one said where no transcript
// reads.
// Asserts GM_ESCALATIONS_FILTERED.unasked_turn_quiet.
#[test]
fn a_notice_within_a_turn_says_nothing() {
    let result = json!({"type": "user", "message": {"content": [{"type": "tool_result"}]}});
    let start = [ended(), opened("human")];
    for last in [
        wrote(),
        result,
        queued("human"),
        queued("task-notification"),
    ] {
        let records = [&start[..], std::slice::from_ref(&last)].concat();
        assert!(!said(&records, NOTICE), "{last}");
    }
    assert!(!said(&start, NOTICE));
    assert!(!said(&[], NOTICE));
    assert_eq!(note(NOTICE, "/nowhere/t.jsonl"), None);
}

// Would catch the line left out of what the prompt hook prints, or said to a subagent.
// Asserts GM_ESCALATIONS_FILTERED.unasked_turn_quiet.
#[test]
fn the_prompt_hook_prints_it_to_the_session_alone() {
    let d = TempDir::new("escalation-unasked-hook");
    std::fs::create_dir_all(d.join(".git")).unwrap();
    let at = d.join("t.jsonl");
    std::fs::write(&at, format!("{}\n", ended())).unwrap();
    let asked = |agent: &str| {
        let e = Event {
            name: "UserPromptSubmit".to_owned(),
            input: json!({"session_id": "t", "prompt": NOTICE, "agent_id": agent, "transcript_path": at.to_string_lossy()}),
        };
        judge(&e, &Session::from_input(&e.input), &d)
    };
    assert_eq!(asked(""), [Answer::Print(LINE.to_owned())]);
    assert!(asked("a1").is_empty());
}
