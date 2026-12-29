// The edits of checks that ran side by side, whichever returned first and whichever page each edits.

use std::path::Path;

use serde_json::{json, Value};

use super::handle;
use karo_os::testkit::memory_clone_at as clone_at;

fn page(n: &str) -> String {
    format!("research/questions/{n}-x.html")
}

fn block(n: &str, old: &str) -> String {
    format!("EDIT {}\n<<<\n{old}\n===\nnew {old}\n>>>\n", page(n))
}

// Sends `check` on question `n` at `at`, as call `tid`.
fn send(root: &Path, check: &str, n: &str, tid: &str, at: f64) {
    let manifest = root.join(tid).join("MANIFEST.md");
    std::fs::create_dir_all(root.join(tid)).unwrap();
    std::fs::write(&manifest, format!("unit: {check}:{n}.drawing#bath abc\n")).unwrap();
    let prompt = format!("Read {}", manifest.display());
    let call = json!({"cwd": root, "tool_name": "Agent", "tool_use_id": tid, "tool_input": {"subagent_type": check, "prompt": prompt}});
    assert_eq!(handle("dispatch", &call, Some(at)), "");
}

// The end of call `tid`, whose agent ran in the foreground and said `reply`: its launch is booked only now.
fn ends(root: &Path, tid: &str, reply: &str) {
    let call = json!({"cwd": root, "tool_name": "Agent", "tool_use_id": tid, "tool_input": {},
        "tool_response": {"status": "completed", "agentId": format!("ag-{tid}"), "content": [{"type": "text", "text": reply}]}});
    assert_eq!(handle("launched", &call, Some(1050.0)), "");
}

// What the freeze says of the edit that `block(n, old)` proposes.
fn asked(root: &Path, n: &str, old: &str) -> String {
    let edit: Value = json!({"cwd": root, "tool_name": "Edit",
        "tool_input": {"file_path": page(n), "old_string": old, "new_string": format!("new {old}")}});
    handle("edit", &edit, Some(1060.0))
}

// Three checks of one page run in the foreground, and the round's first dispatch, whose launch resets the page's edits, ends last. The
// blocks of the two that ended before it stay the round's, and the earlier round's block does not.
// Asserts CHECKS_DECIDE_THEN_FREEZE.round_edits_alone.
#[test]
fn a_check_that_ends_last_keeps_the_edits_of_those_that_ended_before_it() {
    let root = clone_at("side-by-side");
    send(&root, "intro-check", "0105", "t0", 900.0);
    ends(&root, "t0", &block("0105", "earlier"));
    assert_eq!(asked(&root, "0105", "earlier"), "");
    super::super::rounds::record_answer(&root, "intro-check", &["intro-check:0105".to_owned()]);
    send(&root, "quote-check", "0105", "t1", 1000.0);
    send(&root, "record-format", "0105", "t2", 1001.0);
    send(&root, "source-reader", "0105", "t3", 1002.0);
    ends(&root, "t2", &block("0105", "two"));
    ends(&root, "t3", &block("0105", "three"));
    ends(&root, "t1", &block("0105", "one"));
    for old in ["one", "two", "three"] {
        assert_eq!(asked(&root, "0105", old), "", "{old}");
    }
    assert!(asked(&root, "0105", "earlier").contains("none of the 3 edit(s)"));
}

// A reader bundled by source on one page proposes an edit of another. The edit is the other page's too, beside what that page's own check
// proposed, whether it is booked before that check's launch, by a foreground end or by a background return.
// Asserts CHECKS_DECIDE_THEN_FREEZE.round_edits_alone.
#[test]
fn an_edit_of_a_page_the_check_was_not_sent_on_is_that_page_s_too() {
    let root = clone_at("other-page");
    send(&root, "quote-check", "0106", "own", 1000.0);
    send(&root, "source-reader", "0105", "before", 1001.0);
    let two = format!("{}\n{}", block("0105", "here"), block("0106", "there"));
    ends(&root, "before", &two);
    ends(&root, "own", &block("0106", "own"));
    send(&root, "record-format", "0105", "after", 1002.0);
    ends(&root, "after", &block("0106", "after"));
    send(&root, "translation-check", "0105", "back", 1003.0);
    let launch = json!({"cwd": root, "tool_name": "Agent", "tool_use_id": "back", "tool_input": {}, "tool_response": {"status": "async_launched", "agentId": "agb"}});
    assert_eq!(handle("launched", &launch, Some(1003.0)), "");
    let done =
        json!({"cwd": root, "agent_id": "agb", "last_assistant_message": block("0106", "back")});
    assert_eq!(handle("returned", &done, Some(1050.0)), "");
    for old in ["there", "own", "after", "back"] {
        assert_eq!(asked(&root, "0106", old), "", "{old}");
    }
    assert_eq!(asked(&root, "0105", "here"), "");
    // the other page's list holds that page's blocks alone
    let why = asked(&root, "0106", "here");
    assert!(why.contains("none of the 4 edit(s)"), "{why}");
}
