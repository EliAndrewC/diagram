// `foreground-hooks` on a fixture clone with a pool: a known-slow target started in the background with no timeout, any
// other foreground call capped at the knob, the cap said once, and everyone but the coordinating session passing.

use std::path::{Path, PathBuf};

use serde_json::{json, Value};

use super::{judge, SLOW};
use l7r_hooks::protocol::{Answer, Event};
use l7r_os::session::Session;
use l7r_os::tempdir::TempDir;

fn put(path: &Path, text: &str) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

// A clone `c` with a pool of one tree.
pub(super) fn world(tag: &str) -> (TempDir, PathBuf) {
    let dir = TempDir::new(&format!("guard-foreground-{tag}"));
    let clone = dir.path().canonicalize().unwrap().join("c");
    let pool =
        json!({"trees": [{"tree": "/x/b1", "feature": "501", "tasks": ["T30"], "since": ""}]});
    put(&clone.join(".git/builder-pool.json"), &pool.to_string());
    (dir, clone)
}

fn knob(clone: &Path, seconds: &str) {
    let record = json!({"coordinator-foreground-s": {"state": seconds}});
    put(
        &clone.join("docs/settings/switches.json"),
        &record.to_string(),
    );
}

// The answers to `input` where every other guard passes it: the writes kept for that are made, and left out.
pub(super) fn ask(clone: &Path, input: &Value) -> Vec<Answer> {
    let mut answers = asked(clone, input);
    answers.retain(|a| match a {
        Answer::OnPass(w) => {
            (w.apply)(&w.with);
            false
        }
        _ => true,
    });
    answers
}

// The answers as the guard gives them, its kept writes not made: what stands where another guard refuses the call.
pub(super) fn asked(clone: &Path, input: &Value) -> Vec<Answer> {
    l7r_os::log::quiet();
    let e = Event {
        name: "PreToolUse".to_owned(),
        input: input.clone(),
    };
    judge(&e, &Session::from_input(&e.input), Some(clone))
}

// The main session's Bash call of tool input `ti`.
pub(super) fn call(ti: &Value) -> Value {
    json!({"tool_name": "Bash", "tool_input": ti, "session_id": "s1"})
}

pub(super) fn rewritten(answers: &[Answer]) -> Option<&Value> {
    answers.iter().find_map(|a| match a {
        Answer::Rewrite(ti) => Some(ti),
        _ => None,
    })
}

pub(super) fn told(answers: &[Answer]) -> Option<&str> {
    answers.iter().find_map(|a| match a {
        Answer::Notice(t) => Some(t.as_str()),
        _ => None,
    })
}

// Asserts COORDINATOR_ONLY_ORCHESTRATES.long_calls_leave_turn.
#[test]
fn a_known_slow_target_starts_in_the_background_with_no_timeout_to_stop_it() {
    let (_dir, clone) = world("slow");
    for target in SLOW {
        let cmd = format!("cd /x && WAKE_OK=\"its id is needed\" make -s -C /x/c {target} MSG=\"a b\" 2>&1 | tail -3");
        let got = ask(
            &clone,
            &call(&json!({"command": cmd, "timeout": 500_000, "description": "d"})),
        );
        let want = json!({"command": cmd, "description": "d", "run_in_background": true});
        assert_eq!(rewritten(&got), Some(&want));
        let said = told(&got).unwrap();
        assert!(said.contains(&format!("`make {target}` was started in the background")));
    }
    // a mention runs nothing: the call is only capped
    let got = ask(&clone, &call(&json!({"command": "echo make file-staged"})));
    assert_eq!(
        rewritten(&got),
        Some(&json!({"command": "echo make file-staged", "timeout": 5_000}))
    );
}

// Asserts COORDINATOR_ONLY_ORCHESTRATES.long_calls_leave_turn.
#[test]
fn a_slow_target_is_backgrounded_with_the_cap_lifted_too() {
    let (_dir, clone) = world("slow-uncapped");
    knob(&clone, "0");
    let got = ask(&clone, &call(&json!({"command": "make wait-for"})));
    assert_eq!(rewritten(&got).unwrap()["run_in_background"], true);
}

// Asserts COORDINATOR_ONLY_ORCHESTRATES.long_calls_leave_turn.
#[test]
fn any_other_foreground_call_is_capped_at_the_knob() {
    let (_dir, clone) = world("cap");
    let timeout = |ti: Value| rewritten(&ask(&clone, &call(&ti))).map(|t| t["timeout"].clone());
    // unset is the harness's 120 s
    assert_eq!(timeout(json!({"command": "ls"})), Some(json!(5_000)));
    // it waits on nothing: in the background its end would wake the session
    assert_eq!(timeout(json!({"command": "make owe"})), Some(json!(5_000)));
    let long = json!({"command": "make lane", "timeout": 500_000});
    assert_eq!(timeout(long.clone()), Some(json!(5_000)));
    for stands in [5_000, 4_000] {
        assert_eq!(timeout(json!({"command": "ls", "timeout": stands})), None);
    }
    knob(&clone, "40");
    assert_eq!(timeout(long.clone()), Some(json!(40_000)));
    knob(&clone, "0");
    assert_eq!(timeout(long), None);
}

// Asserts COORDINATOR_ONLY_ORCHESTRATES.long_calls_leave_turn.
#[test]
fn the_cap_is_said_once_until_it_changes() {
    let (_dir, clone) = world("once");
    let ls = call(&json!({"command": "ls"}));
    // said beside a call another guard refuses, it is lost, so it is still to be said
    assert!(told(&asked(&clone, &ls)).is_some());
    let first = ask(&clone, &ls);
    let said = told(&first).unwrap();
    assert!(said.contains("capped at 5 s (to change: make tiers SET=coordinator-foreground-s="));
    let again = ask(&clone, &ls);
    assert!(rewritten(&again).is_some() && told(&again).is_none());
    knob(&clone, "30");
    assert!(told(&ask(&clone, &ls)).unwrap().contains("capped at 30 s"));
}

// Asserts COORDINATOR_ONLY_ORCHESTRATES.long_calls_leave_turn.
#[test]
fn a_background_call_and_everyone_but_the_coordinating_session_pass() {
    let (dir, clone) = world("others");
    let slow = json!({"command": "make file-staged", "timeout": 500_000});
    let quiet = |input: &Value| ask(&clone, input).is_empty();
    // already in the background, and no filing: its own timeout is its life there, the session's to set
    assert!(quiet(&call(
        &json!({"command": "make lane-wait", "run_in_background": true, "timeout": 900_000})
    )));
    // a payload with no tool input
    assert!(quiet(&json!({"tool_name": "Bash"})));
    let mut subagent = call(&slow);
    subagent["agent_id"] = json!("a1");
    assert!(quiet(&subagent));
    // a builder dispatched as a top-level session, told by its first prompt
    let own = dir.path().join("own.jsonl");
    let brief = "BUILDER-BRIEF 501 T30 KIND=fix JOBS=1 TREE=/x/b1";
    let row = json!({"type": "user", "message": {"role": "user", "content": brief}});
    put(&own, &format!("{row}\n"));
    let mut builder = call(&slow);
    builder["transcript_path"] = json!(own);
    assert!(quiet(&builder));
    // no clone resolved, and a clone with no pool
    let e = Event {
        name: "PreToolUse".to_owned(),
        input: call(&slow),
    };
    assert!(judge(&e, &Session::from_input(&e.input), None).is_empty());
    std::fs::remove_file(clone.join(".git/builder-pool.json")).unwrap();
    assert!(quiet(&call(&slow)));
}
