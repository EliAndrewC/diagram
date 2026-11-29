//! The lean readers read each field as `Value::pointer` read it (462 T571).

use serde_json::{json, Value};

use super::{tool_row, top_text, usage_row, Block, Text};

fn text(s: &str) -> Text<'_> {
    Text(Some(s.into()))
}

#[test]
fn top_text_is_the_last_text_of_its_key_on_an_object() {
    assert_eq!(
        top_text(r#"{"ev":"x","t":"2026-11-27T02:00:00Z"}"#, "t").as_deref(),
        Some("2026-11-27T02:00:00Z")
    );
    assert_eq!(
        top_text(r#"{"t":"a","n":{"t":"b"},"t":"c"}"#, "t").as_deref(),
        Some("c")
    );
    assert_eq!(top_text(r#"{"t":"ab"}"#, "t").as_deref(), Some("ab"));
    // no text, no object, no key, no JSON, a tail: parsed whole by the caller
    for line in [
        r#"{"t":5}"#,
        r#"{"t":null}"#,
        r#"{"t":true}"#,
        r#"{"t":-1}"#,
        r#"{"t":1.5}"#,
        r#"{"t":[1,{"a":2}]}"#,
        r#"{"t":{"a":true,"b":1.5,"c":-1}}"#,
        r#"["t"]"#,
        r#""t""#,
        "7",
        r#"{"u":"a"}"#,
        r#"{"t":"a""#,
        r#"{"t":"a"} x"#,
    ] {
        assert_eq!(top_text(line, "t"), None, "{line}");
    }
}

#[test]
fn a_usage_row_takes_the_message_fields_and_content_only_where_asked() {
    let line = r#"{"message":{"id":"m1","model":"opus","usage":{"input_tokens":3},"content":[{"type":"tool_use"}],"role":"x"},"timestamp":"T","n":[1]}"#;
    let row = usage_row(line, false).unwrap();
    assert_eq!(
        (row.id, row.model, row.timestamp),
        (text("m1"), text("opus"), text("T"))
    );
    assert_eq!(
        (row.usage, row.content),
        (Some(json!({"input_tokens": 3})), None)
    );
    assert_eq!(
        usage_row(line, true).unwrap().content,
        Some(json!([{"type": "tool_use"}]))
    );
    // a usage of null is a usage, as the pointer found it; a message that is no object holds none
    assert_eq!(
        usage_row(r#"{"message":{"usage":null,"id":7}}"#, false)
            .unwrap()
            .usage,
        Some(Value::Null)
    );
    for line in [
        r#"{"message":[1],"timestamp":3}"#,
        r#"{"message":"m"}"#,
        r#"{"message":true}"#,
        "[1]",
        r#""s""#,
        "1",
    ] {
        let row = usage_row(line, true).unwrap();
        let got = (row.id, row.usage, row.timestamp);
        assert_eq!(got, (Text(None), None, Text(None)), "{line}");
    }
    assert!(usage_row(r#"{"message":"#, false).is_none());
    assert!(usage_row("{} {}", false).is_none());
}

#[test]
fn a_tool_row_takes_its_attachment_and_its_blocks() {
    let line = r#"{"attachment":{"type":"queued_command","prompt":"p","timestamp":"T","x":1},"message":{"content":[{"type":"tool_use","name":"Bash","id":"b1","input":{"command":"ls","task_id":"t","shell_id":"s","n":2}},"text",{"id":"b2","input":[1]}]}}"#;
    let row = tool_row(line).unwrap();
    assert_eq!(
        (row.kind, row.prompt, row.at),
        (text("queued_command"), text("p"), text("T"))
    );
    let full = Block {
        name: text("Bash"),
        id: text("b1"),
        command: text("ls"),
        task_id: text("t"),
        shell_id: text("s"),
    };
    let bare = Block {
        id: text("b2"),
        ..Block::default()
    };
    assert_eq!(row.blocks, vec![full, Block::default(), bare]);
    // a content or attachment that is no list or object holds nothing
    for line in [
        r#"{"message":{"content":"text"},"attachment":[1]}"#,
        r#"{"message":{"content":{"a":1}},"attachment":"a"}"#,
        r#"{"message":{"content":null}}"#,
        "[]",
    ] {
        assert_eq!(tool_row(line).unwrap(), super::ToolRow::default(), "{line}");
    }
    assert!(tool_row("{").is_none());
}

/// Every visitor handed each JSON kind, and asked what it expects: every passed-over visit of each one's expansion reached.
macro_rules! every_kind {
    ($v:expr) => {{
        for json in [
            "true", "-1", "1", "1.5", "null", "\"s\"", "\"s\\n\"", "[1,[2]]", "{}",
        ] {
            let mut de = serde_json::Deserializer::from_str(json);
            let _ = serde::Deserializer::deserialize_any(&mut de, $v);
        }
        let e = <serde_json::Error as serde::de::Error>::invalid_type(
            serde::de::Unexpected::Char('c'),
            &$v,
        );
        assert!(e.to_string().contains("any value"), "{e}");
    }};
}

#[test]
fn each_visitor_passes_over_every_kind_it_does_not_read() {
    use super::{
        BlockVisitor, BlocksVisitor, InputSeed, Level, MessageSeed, TextVisitor, ToolVisitor,
        TopText, UsageSeed,
    };
    every_kind!(TextVisitor);
    every_kind!(TopText("t"));
    every_kind!(UsageSeed(true));
    every_kind!(MessageSeed(true));
    every_kind!(ToolVisitor(Level::Top));
    every_kind!(BlocksVisitor);
    every_kind!(BlockVisitor);
    every_kind!(InputSeed);
}
