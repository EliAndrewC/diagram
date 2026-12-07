//! The decider over a fixture file (`tests/hooks/test-source-block-hooks.sh`, replayed through the shim, is the verdict).

use serde_json::{json, Value};

use super::{decide, report};
use crate::protocol::{Answer, Event};
use crate::shared::session::Session;

const BLOCK: &str =
    "<!-- SOURCE: GM NOTES - DO NOT MODIFY -->\nThe color of the sky.\n<!-- END SOURCE -->";

fn file(tag: &str, text: &str) -> crate::shared::tempdir::Held<String> {
    crate::shared::log::quiet();
    let dir = crate::shared::tempdir::TempDir::new(&format!("guard-source-{tag}"));
    let path = dir.join("doc.md");
    std::fs::write(&path, text).unwrap();
    let held = path.to_string_lossy().into_owned();
    dir.hold(held)
}

fn run(input: &Value) -> Vec<Answer> {
    let e = Event {
        name: "PreToolUse".to_owned(),
        input: json!({"tool_name": "Edit", "tool_input": input}),
    };
    decide(&e, &Session::from_input(&e.input))
}

fn refused(got: &[Answer], words: &str) -> bool {
    matches!(got, [Answer::Refuse(t)] if t.contains(words))
}

#[test]
fn an_edit_inside_a_block_and_a_write_dropping_one_are_named() {
    let path = file("report", &format!("before\n{BLOCK}\nafter\n"));
    assert!(report(&path, " color of ", "")
        .unwrap()
        .contains("anchor lies inside a SOURCE block"));
    assert_eq!(report(&path, "before", ""), None);
    assert_eq!(report(&path, "  ", ""), None);
    assert!(report(&path, "", "all new")
        .unwrap()
        .contains("change or drop 1 SOURCE block(s)"));
    assert_eq!(report(&path, "", &format!("kept {BLOCK}")), None);
    assert_eq!(report("/no/such", "x", ""), None);
    let plain = file("plain", "nothing protected");
    assert_eq!(report(&plain, "nothing", "all new"), None);
}

#[test]
fn the_refusal_and_the_escape() {
    let path = file("decide", &format!("{BLOCK}\n"));
    assert!(refused(
        &run(&json!({"file_path": path, "old_string": "color"})),
        "the GM's own writing"
    ));
    assert!(run(&json!({"file_path": path, "old_string": "color", "new_string": "color SOURCE_EDIT_OK: the GM asked for this spelling"})).is_empty());
    assert!(refused(
        &run(
            &json!({"file_path": path, "old_string": "color", "new_string": "color SOURCE_EDIT_OK"})
        ),
        "with no reason"
    ));
    assert!(run(&json!({"file_path": path, "old_string": "absent"})).is_empty());
    let bare = Event {
        name: "PreToolUse".to_owned(),
        input: json!({}),
    };
    assert!(decide(&bare, &Session::from_input(&bare.input)).is_empty());
}

/// Shaped as the reviewer notes' lines 893 to 919 (479 T16, plan D27): two openings each met by the next before any closing,
/// then a closed block.
const OPEN: &str = "<!-- SOURCE: GM NOTES -->";
const FIRST: &str = "> Okay, carry on then.";
const OURS: &str = "The case (measured 2026-12-02): 106 open, 71 filed.";
const SECOND: &str = "> I see a lot more stuff in the main orchestration session.";
const THEIRS: &str = "The reviewer's measure, repeated on its occasion.";

fn notes() -> String {
    format!(
        "## His forty-ninth message\n\n{OPEN}\n{FIRST}\n\n{OURS}\n\n## His fiftieth message\n\n{OPEN}\n{SECOND}\n\n\
         {THEIRS}\n\n## His fifty-first message\n\n{OPEN}\n> Why am I still seeing so many?\n\n> Also, the third time.\n\
         <!-- END SOURCE -->\n\nafter\n"
    )
}

#[test]
fn an_unclosed_block_is_its_opening_and_its_quoted_lines() {
    let path = file("unclosed", &notes());
    assert_eq!(report(&path, OURS, ""), None);
    assert_eq!(report(&path, THEIRS, ""), None);
    assert_eq!(report(&path, "## His fiftieth message", ""), None);
    for held in [
        FIRST,
        SECOND,
        "Okay, carry on",
        "> Also, the third time.",
        "so many?\n\n> Also",
    ] {
        assert!(report(&path, held, "").is_some(), "{held}");
    }
    let closed = notes().replace(
        &format!("{FIRST}\n"),
        &format!("{FIRST}\n<!-- END SOURCE -->\n"),
    );
    let closed = closed.replace(
        &format!("{SECOND}\n"),
        &format!("{SECOND}\n<!-- END SOURCE -->\n"),
    );
    assert_eq!(report(&path, "", &closed), None);
    let dropped = notes().replace(FIRST, "> Okay.");
    assert!(report(&path, "", &dropped)
        .unwrap()
        .contains("change or drop 1 SOURCE block(s)"));
    // 479 T19: the file's last opening with no closing after it, its quoted words held, the text after them not
    let trailing = file("trailing", &format!("ours\n{OPEN}\n{FIRST}\n\n{OURS}\n"));
    assert!(report(&trailing, "carry on", "").is_some());
    assert_eq!(report(&trailing, OURS, ""), None);
}

#[test]
fn the_blocks_read() {
    let text = notes();
    let got = super::blocks(&text);
    assert_eq!(got.len(), 3);
    assert_eq!(got[0], format!("{OPEN}\n{FIRST}"));
    assert_eq!(got[1], format!("{OPEN}\n{SECOND}"));
    assert!(
        got[2].starts_with(OPEN)
            && got[2].ends_with("<!-- END SOURCE -->")
            && !got[2].contains(THEIRS)
    );
    let gap = format!("{OPEN}\n\n> one\n   \n> two\nours\n{OPEN}\n> three\n<!-- END SOURCE -->");
    assert_eq!(
        super::blocks(&gap)[0],
        format!("{OPEN}\n\n> one\n   \n> two")
    );
    assert_eq!(
        super::blocks(&format!("{OPEN}\n{OPEN}\nlast <!-- END SOURCE -->"))[0],
        OPEN
    );
    assert_eq!(
        super::blocks(&format!("ours\n{OPEN}\n> never closed\n")),
        [format!("{OPEN}\n> never closed")]
    );
}
