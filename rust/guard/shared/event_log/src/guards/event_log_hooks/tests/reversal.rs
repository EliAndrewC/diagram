// The reversal tripwire's Edit wire (`append`'s `reversal:<file>` rows, 449 arbiter fix): a put-back owes the arbiter, stamped with
// its author, only on a file some check has rounds on (477 T726), and a builder's own rows are swept at its hand-in (477 T278).
// Split out of `tests.rs` at the 1,000-line bar by 477 T726.

use std::path::Path;

use serde_json::{json, Value};

use super::super::append;
use super::{clone, none};

// A check state holding one dispatch on each of `subjects`: the rounds a reversal on their files is owed a ruling for (477 T726).
pub(super) fn rounds_on(d: &Path, subjects: &[&str]) {
    std::fs::write(
        d.join(".git/checks-open.json"),
        json!({"dispatches": {"x": {"check": "quote-check", "subjects": subjects, "t": 1}}})
            .to_string(),
    )
    .unwrap();
}

// Asserts ROUND_ARBITER_RULES_AT_TRIPWIRE.reversal_tripped: a put-back on a page with rounds owes the arbiter, stamped with its author.
#[test]
fn an_edit_that_puts_back_replaced_text_owes_the_arbiter() {
    let d = clone("reversal");
    rounds_on(&d, &["q:0001", "q:0002"]);
    let edit = |old: &str, new: &str| json!({"hook_event_name": "PreToolUse", "cwd": d.to_string_lossy(), "tool_name": "Edit", "tool_input": {"file_path": "/research/questions/0001-f.html", "old_string": old, "new_string": new}});
    append(&edit("A", "B"), "1", &d, &none).unwrap();
    append(&edit("B", "A"), "2", &d, &none).unwrap();
    let owed = std::fs::read_to_string(d.join(".git/arbiter-owed.json")).unwrap();
    assert!(owed.contains("reversal:/research/questions/0001-f.html"));
    std::fs::remove_file(d.join(".git/arbiter-owed.json")).unwrap();
    // the put-back's author is stamped on the trigger, so only its own dispatches are held (449 arbiter fix)
    let by = |old: &str, new: &str| json!({"hook_event_name": "PreToolUse", "session_id": "s1", "agent_id": "b1", "cwd": d.to_string_lossy(), "tool_name": "Edit", "tool_input": {"file_path": "/research/questions/0002-g.html", "old_string": old, "new_string": new}});
    append(&by("A", "B"), "4", &d, &none).unwrap();
    append(&by("B", "A"), "5", &d, &none).unwrap();
    let row: Value =
        serde_json::from_str(&std::fs::read_to_string(d.join(".git/arbiter-owed.json")).unwrap())
            .unwrap();
    assert_eq!(
        (
            row["reversal:/research/questions/0002-g.html"]["sid"].as_str(),
            row["reversal:/research/questions/0002-g.html"]["by"].as_str()
        ),
        (Some("s1"), Some("b1"))
    );
    std::fs::remove_file(d.join(".git/arbiter-owed.json")).unwrap();
    append(&edit("A", "C"), "3", &d, &none).unwrap();
    assert!(!d.join(".git/arbiter-owed.json").exists());
}

// 477 T278: a builder's own reversal rows are swept when its `make builder-done` returns - the rows hold only its dispatches, which
// end there, so nothing else rules or sweeps them (43 such rows in arbiter-owed.json, 2026-12-09). Another builder's row stays.
// Asserts ROUND_ARBITER_RULES_AT_TRIPWIRE.reversal_tripped: the row holds only its builder, and goes with its hand-in.
#[test]
fn a_builder_s_own_reversals_are_swept_at_its_hand_in() {
    let d = clone("reversal-swept");
    rounds_on(&d, &["q:0001", "q:0002"]);
    let edit = |by: &str, file: &str, old: &str, new: &str| json!({"hook_event_name": "PreToolUse", "session_id": "s1", "agent_id": by, "cwd": d.to_string_lossy(), "tool_name": "Edit", "tool_input": {"file_path": file, "old_string": old, "new_string": new}});
    for (n, (by, file)) in [
        ("b1", "/research/questions/0001-f.html"),
        ("b2", "/research/questions/0002-g.html"),
    ]
    .into_iter()
    .enumerate()
    {
        append(&edit(by, file, "A", "B"), &format!("{n}a"), &d, &none).unwrap();
        append(&edit(by, file, "B", "A"), &format!("{n}b"), &d, &none).unwrap();
    }
    let bash = |ev: &str, by: &str, cmd: &str| json!({"hook_event_name": ev, "session_id": "s1", "agent_id": by, "cwd": d.to_string_lossy(), "tool_name": "Bash", "tool_input": {"command": cmd}});
    let rows = || l7r_check_rounds::checks::arbiter::owed(&d);
    // a failed hand-in, another command, or the session's own call sweeps nothing
    append(
        &bash(
            "PostToolUseFailure",
            "b1",
            "cd /t && make builder-done T=T1 F=9",
        ),
        "3",
        &d,
        &none,
    )
    .unwrap();
    append(
        &bash("PostToolUse", "b1", "make builder-checks CRATE=x"),
        "4",
        &d,
        &none,
    )
    .unwrap();
    append(
        &bash("PostToolUse", "", "make builder-done T=T1 F=9"),
        "5",
        &d,
        &none,
    )
    .unwrap();
    assert!(
        rows().contains_key("reversal:/research/questions/0001-f.html")
            && rows().contains_key("reversal:/research/questions/0002-g.html")
    );
    append(
        &bash(
            "PostToolUse",
            "b1",
            "cd /t && make builder-done T=T1 F=9 MSG=\"s\"",
        ),
        "6",
        &d,
        &none,
    )
    .unwrap();
    assert!(!rows().contains_key("reversal:/research/questions/0001-f.html"));
    assert!(rows().contains_key("reversal:/research/questions/0002-g.html"));
}

// 477 T726 (ask:b4-facts-reversal): a reversal owes the arbiter only on a file some check has dispatched rounds on - the rounds
// `make arbiter-bundle` puts to the ruling. A file with none (a builder's own code, a page no check has read) owes nothing: its
// bundle is refused as empty, and the owed row held the coordinator 17 minutes on 2026-12-17.
// Asserts ROUND_ARBITER_RULES_AT_TRIPWIRE.reversal_tripped: no rounds, no trip.
#[test]
fn a_reversal_owes_the_arbiter_only_where_a_check_has_rounds() {
    let d = clone("reversal-rounds");
    let page = "/t/research/questions/0123-a-page.html";
    let edit = |file: &str, old: &str, new: &str| json!({"hook_event_name": "PreToolUse", "cwd": d.to_string_lossy(), "tool_name": "Edit", "tool_input": {"file_path": file, "old_string": old, "new_string": new}});
    let owed = || l7r_check_rounds::checks::arbiter::owed(&d);
    for (n, file) in [page, "/t/rust/facts.rs"].into_iter().enumerate() {
        append(&edit(file, "A", "B"), &format!("{n}a"), &d, &none).unwrap();
        append(&edit(file, "B", "A"), &format!("{n}b"), &d, &none).unwrap();
    }
    assert!(owed().is_empty());
    // a dispatch on another subject is no round on this one
    rounds_on(&d, &["q:0999"]);
    append(&edit(page, "A", "C"), "2a", &d, &none).unwrap();
    append(&edit(page, "C", "A"), "2b", &d, &none).unwrap();
    assert!(owed().is_empty());
    rounds_on(&d, &["q:0123"]);
    append(&edit(page, "A", "D"), "3a", &d, &none).unwrap();
    append(&edit(page, "D", "A"), "3b", &d, &none).unwrap();
    append(&edit("/t/rust/facts.rs", "A", "E"), "4a", &d, &none).unwrap();
    append(&edit("/t/rust/facts.rs", "E", "A"), "4b", &d, &none).unwrap();
    assert_eq!(
        owed().keys().cloned().collect::<Vec<_>>(),
        [format!("reversal:{page}")]
    );
}
