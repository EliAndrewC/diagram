// The decider alone; the suite (`tests/hooks/test-gate-hooks.sh`) drives the binary.

use serde_json::json;

use super::decide;
use karo_hooks::protocol::{Answer, Event};
use karo_os::session::Session;

fn bash(cmd: &str) -> Event {
    Event {
        name: "PreToolUse".to_owned(),
        input: json!({"tool_name": "Bash", "session_id": "s", "tool_input": {"command": cmd}}),
    }
}

fn run(e: &Event) -> Vec<Answer> {
    karo_os::log::quiet();
    decide(e, &Session::from_input(&json!({})))
}

// Asserts GATE_RUNS_WHOLE_SUITE.reasoned_escape.
#[test]
fn gate_ok_stands_aside_with_a_reason_and_refuses_without() {
    assert!(run(&bash(
        "make quick && make done  # GATE_OK: comparing the two"
    ))
    .is_empty());
    assert!(
        matches!(&run(&bash("make done  # GATE_OK"))[..], [Answer::Refuse(w)] if w.contains("GATE_OK with no reason"))
    );
}

// Catches another gate's escape standing this guard aside, as REVIEW_GATE_OK did by the letters it ends in.
// Asserts GATE_RUNS_WHOLE_SUITE.reasoned_escape.
#[test]
fn a_longer_token_is_not_this_guard_s_escape() {
    let got = run(&bash(
        "make quick; make done  # REVIEW_GATE_OK: the files all ran",
    ));
    assert!(
        matches!(&got[..], [Answer::Rewrite(v), Answer::Notice(_)] if v["command"] == "make doc-checks; make done  # REVIEW_GATE_OK: the files all ran")
    );
    assert!(run(&bash("make done  # REVIEW_GATE_OK")).is_empty());
}

// Catches the rewrite logged under its event's name, so that its entry named no rule.
// Asserts GATE_RUNS_WHOLE_SUITE.quick_folded.
#[test]
fn the_rewrite_is_logged_under_its_rule() {
    let rows = karo_os::testkit::logged(|| {
        run(&bash("make quick && make done"));
    });
    assert_eq!(rows, ["gate rewrote quick-folded"]);
}

// Asserts GATE_RUNS_WHOLE_SUITE.quick_folded.
#[test]
fn quick_beside_done_is_rewritten_to_doc_checks() {
    let got = run(&bash("make quick && make done"));
    assert!(
        matches!(&got[..], [Answer::Rewrite(v), Answer::Notice(n)] if v["command"] == "make doc-checks && make done" && n.contains("doc-checks"))
    );
}

#[test]
fn a_subset_run_arms_nothing_and_another_tool_is_not_read() {
    assert!(run(&bash("make done")).is_empty());
    assert!(run(&bash("python3 -m pytest t.py -k \"a or b\"")).is_empty());
    assert!(run(&bash("make done")).is_empty());
    let edit = Event {
        name: "PreToolUse".to_owned(),
        input: json!({"tool_name": "Edit", "tool_input": {"file_path": "a.py"}}),
    };
    assert!(run(&edit).is_empty());
}
