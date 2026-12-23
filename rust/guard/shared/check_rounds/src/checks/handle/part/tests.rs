// The scan of the rows against the whole parse (451 T490): every shape's rows the same both ways.

use serde_json::Value;

use super::{rows_at, rows_in, rows_of, Row, Skip, Top};
use crate::checks::parsed;
use l7r_base::pyjson::falsy;

// A dispatch's `wave` and `reply` read as their truth, for every kind of JSON value: the truth is `!falsy`, as `concerns` read it.
#[test]
fn a_row_s_truths_are_the_whole_parse_s() {
    let values = [
        "null",
        "true",
        "false",
        "0",
        "1",
        "-1",
        "0.0",
        "-0.0",
        "1.5",
        "\"\"",
        "\"x\"",
        "\"\\u00e9\"",
        "[]",
        "[0]",
        "[[], {}]",
        "{}",
        "{\"a\": 1}",
        "{\"a\": {\"b\": [null]}}",
        "18446744073709551615",
    ];
    for v in values {
        let text = format!(
            r#"{{"dispatches": {{"t": {{"aid": "a", "state": 1, "wave": {v}, "reply": {v}, "t": {v}, "owed": {v}}}}}}}"#
        );
        let rows = rows_in(&text);
        let whole: Value = serde_json::from_str(&text).unwrap();
        let d = &whole["dispatches"]["t"];
        assert_eq!(rows["t"], Row::of(d), "{v}");
        assert_eq!(rows["t"].wave, !falsy(d.get("wave")), "{v}");
        assert_eq!(rows["t"].state, "", "{v}");
    }
}

// Every shape the scan cannot take, or takes, gives the whole parse's rows; a file that is not there gives none.
#[test]
fn every_shape_reads_as_the_whole_parse() {
    let shapes = [
        "",
        "not json",
        "[]",
        "1",
        "{} x",
        r#"{"dispatches": []}"#,
        r#"{"dispatches": {"a": 1}}"#,
        r#"{"dispatches": {"a": {"x": 1e400}}}"#,
        r#"{"versions": {"s": [1e400]}}"#,
        r#"{"seen": "\ud800"}"#,
        r#"{"dispatches": {"a": {"aid": "x"}, "a": {"aid": "y"}}, "feature": "f"}"#,
        r#"{"dispatches": {"a": {"aid": "x"}}, "dispatches": {"b": {"aid": "z"}}}"#,
        r#"{"dispatches": {"a": {"aid": "x", "aid": 2}}, "versions": {"s": [["b"]]}, "seen": {"q": 1}, "plan_holds": {}}"#,
        r#"{"feature": "f", "feature": "g", "rounds": {"u": 1}}"#,
    ];
    for shape in shapes {
        let want = parsed(shape);
        let rows = rows_of(&want).unwrap_or_default();
        assert_eq!(rows_in(shape), rows, "{shape}");
    }
    assert!(rows_at(std::path::Path::new("/nonexistent-l7r/x.json")).is_empty());
}

// The visitors' words, which serde shows only in an error: the three a shape reaches, and the scan's, which none can.
#[test]
fn each_visitor_says_what_it_expects() {
    let err = |text: &str| serde_json::from_str::<Value>(text).map(|_| ()).err();
    assert!(err("{}").is_none());
    let said = format!("{}", &Skip as &dyn serde::de::Expected);
    assert_eq!(said, "any JSON value");
    for (text, words) in [
        ("[]", "the check state"),
        (r#"{"dispatches": []}"#, "the dispatches"),
        (r#"{"dispatches": {"a": 1}}"#, "a dispatch"),
    ] {
        let mut de = serde_json::Deserializer::from_str(text);
        let got = serde::de::DeserializeSeed::deserialize(Top, &mut de);
        assert!(got.err().unwrap().to_string().contains(words), "{text}");
    }
}
