// A builder's call that only sleeps while its plan review has no reply is refused naming `make wait-reply FORM=plan-review` and the
// launch's output file; a sleep with no review in flight, or one whose notification has come, a wait on a process, a call that does more
// than sleep and the escape pass.

use serde_json::json;

use super::{put, refusal, world};

const OUT: &str = "/tmp/claude-1000/-diagram/s/tasks/abc123.output";

// The builder's transcript: its brief, then its spec-fidelity plan review launched, and its notification where `woke`.
fn launched(w: &super::World, woke: bool) {
    let own = w.base.join("s/subagents/agent-a1.jsonl");
    let brief = std::fs::read_to_string(&own).unwrap();
    let call = json!({"type": "assistant", "message": {"content": [{"type": "tool_use", "id": "tu1", "name": "Agent", "input": {"subagent_type": "spec-fidelity", "prompt": "MODE 4"}}]}});
    let text = format!("Async agent launched successfully.\nagentId: abc123 (internal ID)\noutput_file: {OUT}\nDo NOT Read this file.");
    let back = json!({"type": "user", "message": {"content": [{"type": "tool_result", "tool_use_id": "tu1", "content": [{"type": "text", "text": text}]}]}});
    let mut rows = format!("{brief}{call}\n{back}\n");
    if woke {
        let note = json!({"type": "user", "message": {"content": "<task-notification>\n<task-id>abc123</task-id>\n"}});
        rows.push_str(&note.to_string());
        rows.push('\n');
    }
    put(&own, &rows);
}

// Asserts NO_POLLING.review_waited_by_reply.
#[test]
fn a_sleep_while_the_plan_review_is_unanswered_is_refused_naming_make_wait_reply() {
    let w = world("sleep", &["T06"], "");
    launched(&w, false);
    let tree = w.tree.display().to_string();
    for cmd in [
        "sleep 150".to_owned(),
        "timeout 170 tail -f /dev/null".to_owned(),
        format!("cd {tree} && timeout 170 tail --pid=$$ -f /dev/null"),
        "echo waiting; sleep 60 && sleep 60".to_owned(),
        "timeout -s KILL 170 tail -F /dev/null".to_owned(),
    ] {
        let said = w.bash(&cmd);
        let text = refusal(&said).unwrap_or_else(|| panic!("refused: {cmd}"));
        assert!(text.contains("make wait-reply FORM=plan-review"), "{text}");
        assert!(text.contains(&format!("OUTPUT={OUT}")), "{text}");
        assert!(text.contains("470 T06"), "{text}");
    }
    // the escape, and its reason floor
    assert!(w
        .bash("sleep 150  # REVIEW_SLEEP_OK: a file lock held elsewhere")
        .is_empty());
    let bare = w.bash("sleep 150  # REVIEW_SLEEP_OK");
    assert!(refusal(&bare).is_some_and(|t| t.contains("REVIEW_SLEEP_OK")));
}

// Asserts NO_POLLING.review_waited_by_reply.
#[test]
fn a_wait_on_a_process_or_a_call_that_does_more_than_sleep_passes() {
    let w = world("sleep-pass", &["T06"], "");
    launched(&w, false);
    for cmd in [
        "timeout 170 tail --pid=4242 -f /dev/null",
        "timeout 170 tail --pid 4242 -f /dev/null",
        "make wait-reply FORM=plan-review OUTPUT=/x REPLY=/tmp/claude-1/r",
        "sleep 5 && make plan-delta F=477",
        "tail -f build.log",
        "echo done",
        "",
    ] {
        assert!(w.bash(cmd).is_empty(), "{cmd}");
    }
    // the main session and an agent with no marker are no builder
    assert!(w
        .ask("", "Bash", &json!({"command": "sleep 150"}), &w.tree)
        .is_empty());
    assert!(w
        .ask("a9", "Bash", &json!({"command": "sleep 150"}), &w.tree)
        .is_empty());
}

// Asserts NO_POLLING.review_waited_by_reply.
#[test]
fn a_sleep_with_no_review_in_flight_passes() {
    let w = world("sleep-none", &["T06"], "");
    assert!(w.bash("sleep 150").is_empty());
    launched(&w, true);
    assert!(w.bash("sleep 150").is_empty());
}

// Asserts NO_POLLING.review_waited_by_reply.
#[test]
fn the_sleep_reader_takes_paths_assignments_and_odd_words() {
    use crate::guards::builder_confine_hooks::sleep::only_sleeps;
    for cmd in [
        "/bin/sleep 5",
        "X=1 sleep 5",
        "X=1; sleep 5",
        "timeout --foreground 170 tail --follow=name /dev/null",
        "tail --pid= -f /dev/null",
        "timeout -k 5 170 sleep 160",
    ] {
        assert!(only_sleeps(cmd), "{cmd}");
    }
    for cmd in [
        "sleep 5 && echo 'unclosed",
        "timeout 170",
        "tail --pid 99 -f /dev/null",
        "tail /dev/null",
        "tail -f /tmp/x",
        "cd /x",
        "timeout -s",
    ] {
        assert!(!only_sleeps(cmd), "{cmd}");
    }
}

// Asserts NO_POLLING.review_waited_by_reply.
#[test]
fn a_launch_that_names_no_output_file_is_refused_naming_its_place() {
    let w = world("sleep-nofile", &["T06"], "");
    let own = w.base.join("s/subagents/agent-a1.jsonl");
    let brief = std::fs::read_to_string(&own).unwrap();
    let call = json!({"type": "assistant", "message": {"content": [{"type": "tool_use", "id": "tu1", "name": "Agent", "input": {"subagent_type": "spec-fidelity"}}]}});
    let back = json!({"type": "user", "message": {"content": [{"type": "tool_result", "tool_use_id": "tu1", "content": "agentId: abc123 (internal)"}]}});
    put(&own, &format!("{brief}{call}\n{back}\n"));
    let said = w.bash("sleep 150");
    let text = refusal(&said).expect("refused");
    assert!(text.contains("OUTPUT=<the launch's output_file>"), "{text}");
}
