// The coordinating session's own commands in a row: which count, what ends a row, and the refusal past the setting with its escape.

use std::path::Path;

use serde_json::{json, Value};

use super::super::tests::{ask, put, result, user, world};
use super::{refusal, TOKEN};
use l7r_hooks::protocol::Answer;
use l7r_lane_facts::hand_over::HAND_OVER;

const NOTE: &str = "<task-notification>\n<task-id>";

// One message of the session's: its calls, each a tool and its input, their ids `<msg>-<n>`.
fn called(msg: &str, calls: &[(&str, Value)]) -> Value {
    let blocks: Vec<Value> = calls
        .iter()
        .enumerate()
        .map(|(n, (tool, input))| json!({"type": "tool_use", "id": format!("{msg}-{n}"), "name": tool, "input": input}))
        .collect();
    json!({"type": "assistant", "message": {"id": msg, "role": "assistant", "content": blocks}})
}

fn bash(cmd: &str) -> Vec<(&'static str, Value)> {
    vec![("Bash", json!({"command": cmd}))]
}

// `n` greps, a message each, the first `m<from>`.
fn greps(from: usize, n: usize) -> Vec<Value> {
    let one = |i: usize| [called(&format!("m{i}"), &bash("grep -n x y")), result("")];
    (from..from + n).flat_map(one).collect()
}

// Whether a next call `tool` with `input` is refused after `rows`.
fn refused_with(rows: &[Value], tool: &str, input: &Value) -> Option<String> {
    let (_dir, clone) = world("by-hand");
    let path = clone.join("s.jsonl");
    let text: Vec<String> = rows.iter().map(Value::to_string).collect();
    put(&path, &(text.join("\n") + "\n"));
    asked(&clone, &path, tool, input)
}

fn asked(clone: &Path, path: &Path, tool: &str, input: &Value) -> Option<String> {
    let input = json!({"tool_name": tool, "tool_input": input, "tool_use_id": "now", "transcript_path": path, "session_id": "s1", "cwd": clone});
    ask(clone, "PreToolUse", &input)
        .into_iter()
        .find_map(|a| match a {
            Answer::Refuse(said) => Some(said),
            _ => None,
        })
}

fn refused(rows: &[Value]) -> bool {
    refused_with(rows, "Bash", &json!({"command": "cat log"})).is_some()
}

fn begun(rows: Vec<Value>) -> Vec<Value> {
    let mut all = vec![user("look at this", "2026-12-25T10:00:00.000Z")];
    all.extend(rows);
    all
}

// Would catch a hunt let run on, one refused too early, and a way of handing it over refused with it.
// Asserts COORDINATOR_ONLY_ORCHESTRATES.hunt_handed_over.
#[test]
fn past_the_setting_the_next_command_is_refused_and_the_hand_over_passes() {
    assert!(!refused(&begun(greps(0, 7))));
    let rows = begun(greps(0, 8));
    let said = refused_with(&rows, "Bash", &json!({"command": "cat log"}));
    assert_eq!(said, Some(refusal(8)));
    assert!(refusal(8).contains(HAND_OVER));
    for (tool, input) in [
        ("Read", json!({"file_path": "/x"})),
        ("Edit", json!({"file_path": "/x"})),
    ] {
        assert!(refused_with(&rows, tool, &input).is_some(), "{tool}");
    }
    for (tool, input) in [
        ("Agent", json!({"prompt": "look"})),
        ("ToolSearch", json!({"query": "x"})),
        ("Bash", json!({"command": HAND_OVER})),
        ("Bash", json!({"command": "make lane"})),
    ] {
        assert_eq!(refused_with(&rows, tool, &input), None, "{tool} {input}");
    }
}

// Would catch a hunt that starts afresh each time one of its own commands ends in the background, or a Stop is held.
// Asserts COORDINATOR_ONLY_ORCHESTRATES.hunt_handed_over.
#[test]
fn a_command_s_end_and_a_held_stop_go_on_with_the_row() {
    let mut held = user("Stop hook feedback:\nno", "2026-12-25T10:02:00.000Z");
    held["isMeta"] = json!(true);
    let own_end = user(
        &format!("{NOTE}b3ph5o5dr</task-id>"),
        "2026-12-25T10:01:00.000Z",
    );
    for between in [own_end, held] {
        let mut rows = begun(greps(0, 5));
        rows.push(between);
        rows.extend(greps(5, 3));
        assert!(refused(&rows));
    }
}

// Would catch two pieces of work added up into one hunt.
// Asserts COORDINATOR_ONLY_ORCHESTRATES.hunt_handed_over.
#[test]
fn other_work_ends_the_row() {
    let at = "2026-12-25T10:01:00.000Z";
    let mut timer = user("the half hour's check", at);
    timer["isMeta"] = json!(true);
    timer["scheduledTaskId"] = json!("t1");
    let mut peer = user("from another session", at);
    peer["isMeta"] = json!(true);
    peer["origin"] = json!({"kind": "peer"});
    let typed = json!({"type": "attachment", "timestamp": at, "attachment": {"type": "queued_command", "origin": {"kind": "human"}, "prompt": "and?"}});
    let watchdog =
        format!("{NOTE}x1</task-id><summary>Stop hook feedback</summary> wake: watchdog: a stall");
    let ends = [
        user("another thing", at),
        user(&watchdog, at),
        user(&format!("{NOTE}a0123456789abcdef</task-id>"), at),
        timer,
        peer,
        typed,
        called("h1", &[("Agent", json!({"prompt": "look"}))]),
        called("h2", &bash("make task-add FORM=file TITLE=\"x\"")),
        called(
            "h3",
            &bash(&format!("{TOKEN}=\"the GM asked me for it\" ls")),
        ),
    ];
    for end in ends {
        let mut rows = begun(greps(0, 8));
        rows.push(end.clone());
        rows.extend(greps(8, 7));
        assert!(!refused(&rows), "{end}");
        rows.extend(greps(20, 1));
        assert!(refused(&rows), "{end}");
    }
}

// Would catch a batch counted call by call, which would teach the session to send its reads one at a time; a make target counted; and the
// calls sent beside the asked one counted before it.
// Asserts COORDINATOR_ONLY_ORCHESTRATES.hunt_handed_over.
#[test]
fn a_batch_is_one_command_and_a_make_target_none() {
    let read = || ("Read", json!({"file_path": "/x"}));
    let mut rows = begun(greps(0, 5));
    rows.push(called("b1", &[read(), read(), read(), read()]));
    rows.push(called("k1", &bash("make lane")));
    let mut now = called("b2", &[read(), read(), read()]);
    now["message"]["content"][1]["id"] = json!("now");
    rows.push(now);
    assert!(!refused(&rows));
    rows.pop();
    rows.extend(greps(30, 2));
    assert!(refused(&rows));
}

// Would catch an escape with no reason let through, and one with its reason refused or not recorded.
// Asserts COORDINATOR_ONLY_ORCHESTRATES.hunt_handed_over.
#[test]
fn the_escape_wants_its_reason() {
    let rows = begun(greps(0, 8));
    let with = |cmd: String| refused_with(&rows, "Bash", &json!({ "command": cmd }));
    assert_eq!(
        with(format!("{TOKEN}=\"the GM asked me for it\" cat log")),
        None
    );
    let said = with(format!("{TOKEN}=x cat log")).unwrap();
    assert!(said.contains(&format!("{TOKEN} with no reason given")));
}

// Would catch the setting not read, and 0 taken for a limit of none in place of no limit.
// Asserts COORDINATOR_ONLY_ORCHESTRATES.hunt_handed_over.
#[test]
fn the_setting_moves_the_limit_and_0_lifts_it() {
    let (_dir, clone) = world("by-hand-set");
    let list =
        json!({"coordinator-by-hand": {"takes": "whole", "default": "8", "sets": "x", "why": "x"}});
    put(&clone.join("docs/settings/knobs.json"), &list.to_string());
    let path = clone.join("s.jsonl");
    let text: Vec<String> = begun(greps(0, 9)).iter().map(Value::to_string).collect();
    put(&path, &(text.join("\n") + "\n"));
    for (state, limit) in [("3", Some(3)), ("0", None), ("20", None)] {
        let set = json!({"coordinator-by-hand": {"state": state}}).to_string();
        put(&clone.join("docs/settings/switches.json"), &set);
        let said = asked(&clone, &path, "Bash", &json!({"command": "cat log"}));
        assert_eq!(said, limit.map(refusal), "{state}");
    }
}
