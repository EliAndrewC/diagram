//! The raw first filter reads each value written after its key (462 T608).

use super::{every, value, Key, Raw};

#[test]
fn a_value_is_read_raw_only_where_it_is_a_plain_text() {
    assert_eq!(value(r#""ab","x":1"#), Raw::Text("ab"));
    assert_eq!(value(r#" "ab""#), Raw::Text("ab"));
    assert_eq!(value(r#""""#), Raw::Text(""));
    assert_eq!(value(r#""a\"b""#), Raw::Escaped);
    assert_eq!(value(r#""a"#), Raw::Escaped);
    for other in ["5}", "null", "[1]", r#"{"a":1}"#, ""] {
        assert_eq!(value(other), Raw::Other, "{other}");
    }
}

#[test]
fn every_value_of_the_key_must_hold_and_one_must_be_written() {
    let outside = |r: Raw<'_>| matches!(r, Raw::Text(t) if t < "b");
    let t = &Key::new("t");
    assert!(every(r#"{"t":"a","u":2}"#, t, outside));
    assert!(every(r#"{"t": "a","n":{"t":"a"}}"#, t, outside));
    // a nested value of the same key that does not hold keeps the line
    assert!(!every(r#"{"t":"a","n":{"t":"c"}}"#, t, outside));
    assert!(!every(r#"{"t":"c"}"#, t, outside));
    assert!(!every(r#"{"t":5}"#, t, outside));
    assert!(!every(r#"{"t":"a\"b"}"#, t, outside));
    // no key written: kept, for the caller's full reading
    assert!(!every(r#"{"u":"a"}"#, t, outside));
    // a text's content is never taken for a key: its quotes are escaped
    assert!(!every(r#"{"u":"say \"t\":\"a\""}"#, t, outside));
    // the key's own name, not a longer one ending in it
    assert!(!every(r#"{"at":"a"}"#, t, outside));
}
