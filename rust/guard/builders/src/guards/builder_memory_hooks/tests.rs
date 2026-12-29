// `builder-memory-hooks`: a standing warning is printed once, to the tree's own builder.

use serde_json::{json, Value};

use super::{decide, GUARD};
use crate::guards::builder_confine_hooks::tests::{put, world, World};
use karo_hooks::protocol::{Answer, Event};
use karo_lane_facts::tree_memory;
use karo_os::session::Session;

// What the guard says after a Bash call of `agent` (the main session where empty).
pub(super) fn ask(w: &World, agent: &str) -> Vec<String> {
    karo_os::log::quiet();
    let mut input = json!({"tool_name": "Bash", "cwd": w.tree, "tool_input": {"command": "ls"},
        "transcript_path": w.base.join("s.jsonl")});
    if !agent.is_empty() {
        input["agent_id"] = json!(agent);
    }
    let e = Event {
        name: "PostToolUse".to_owned(),
        input,
    };
    let answers = decide(&e, &Session::from_input(&e.input));
    answers
        .into_iter()
        .filter_map(|a| match a {
            Answer::Notice(text) => Some(text),
            _ => None,
        })
        .collect()
}

fn warn(w: &World, holder: &str, record: &Value) {
    let file = tree_memory::file(&w.clone.join(".git"), holder);
    put(&file, &record.to_string());
}

// Asserts BUILDER_MEMORY_WARNED.once_a_crossing.
// Asserts BUILDER_MEMORY_WARNED.own_builder_alone.
#[test]
fn a_warning_is_said_once_to_the_tree_s_own_builder() {
    let w = world("memory", &["T06"], "");
    let record = json!({"utc": "2026-12-22T21:01:06Z", "gib": "3.52", "cap": "3", "pid": "22",
        "args": "python3 /tmp/x.py", "args_gib": "3.37"});
    assert!(ask(&w, "a1").is_empty());
    // another task's warning is not this builder's
    warn(&w, "470 T07", &record);
    assert!(ask(&w, "a1").is_empty());
    warn(&w, "470 T06", &record);
    // the main session, and an agent with no brief, leave it standing
    assert!(ask(&w, "").is_empty() && ask(&w, "a9").is_empty());
    let said = ask(&w, "a1");
    assert_eq!(said.len(), 1);
    assert!(said[0].starts_with(
        "builder-memory: your tree's processes took 3.52 GiB of memory at 2026-12-22T21:01:06Z, past the 3 GiB one builder may take. The \
         largest: `python3 /tmp/x.py` (3.37 GiB, pid 22). Stop what holds"
    ));
    assert!(ask(&w, "a1").is_empty());
}

// Asserts BUILDER_MEMORY_WARNED.warned_at_next_call.
#[test]
fn a_warning_with_no_process_read_names_none_and_a_failed_call_is_told_too() {
    let w = world("memory-none", &["T06"], "");
    warn(
        &w,
        "470 T06",
        &json!({"utc": "u", "gib": "3.10", "cap": "3"}),
    );
    assert!(ask(&w, "a1")[0].contains("may take. Stop what holds"));
    // a call that memguard ended comes back as a failure
    assert!(GUARD.events.contains(&"PostToolUseFailure"));
}
