// A check's reply read from a saved file and from a transcript.

use super::{reply_of, reply_text};
fn put(root: &std::path::Path, name: &str, text: &str) {
    std::fs::write(root.join(name), text).unwrap();
}

#[test]
fn a_saved_reply_has_its_markup_restored_only_where_its_edit_markers_are_escaped() {
    let rec = crate::checks::scratch("core-reply-saved");
    put(&rec, "r.md", "x\r\n&lt;&lt;&lt; kept");
    let at = |n: &str| rec.join(n).to_string_lossy().into_owned();
    assert_eq!(reply_of(&rec, &at("r.md")).unwrap(), "x\n<<< kept");
    put(&rec, "s.md", "&lt;&lt;&lt;\n<<<");
    assert_eq!(reply_of(&rec, &at("s.md")).unwrap(), "&lt;&lt;&lt;\n<<<");
    assert!(reply_of(&rec, &at("none.md")).is_err());
}

#[test]
fn a_transcript_gives_its_last_assistant_reply() {
    let rec = crate::checks::scratch("core-reply-transcript");
    let text = |lines: &[&str]| lines.join("\n") + "\n";
    put(
        &rec,
        "a.jsonl",
        &text(&[
            r#"{"type": "assistant", "message": {"content": [{"type": "text", "text": "one"}, {"type": "text", "text": " two"}]}}"#,
            r#"{"type": "assistant", "message": {"content": [{"type": "tool_use"}]}}"#,
            r#"{"type": "user", "message": "a string, never read"}"#,
            r#"{"type": "assistant", "message": {"content": "not a list"}}"#,
            r#"{"type": "assistant"}"#,
            "not json",
        ]),
    );
    assert_eq!(reply_text(&rec.join("a.jsonl")).unwrap(), "one two");
    put(&rec, "b.output", &text(&["5"]));
    assert!(reply_text(&rec.join("b.output")).is_err());
    put(
        &rec,
        "c.jsonl",
        &text(&[r#"{"type": "assistant", "message": [1]}"#]),
    );
    assert!(reply_text(&rec.join("c.jsonl")).is_err());
    put(
        &rec,
        "d.jsonl",
        &text(&[r#"{"type": "assistant", "message": {"content": [1]}}"#]),
    );
    assert!(reply_text(&rec.join("d.jsonl")).is_err());
    put(
        &rec,
        "e.jsonl",
        &text(&[r#"{"type": "assistant", "message": {"content": [{"type": "text", "text": 1}]}}"#]),
    );
    assert!(reply_text(&rec.join("e.jsonl")).is_err());
    put(
        &rec,
        "f.jsonl",
        &text(&[r#"{"type": "assistant", "message": {"content": [{"type": "text"}]}}"#]),
    );
    assert_eq!(reply_text(&rec.join("f.jsonl")).unwrap(), "");
    put(&rec, ".jsonl", "&lt;&lt;&lt;");
    assert_eq!(reply_text(&rec.join(".jsonl")).unwrap(), "<<<");
}
