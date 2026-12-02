//! The quote readers' escapes and unclosed strings on texts written here (lane-74's fix-up r118: the walk's tests reached none).

use super::{assigned_word, nested_spans, substitution_end};

fn chars(text: &str) -> Vec<char> {
    text.chars().collect()
}

#[test]
fn an_escape_inside_a_substitution_closes_nothing() {
    // the nesting scan: a `\)` in a double-quoted string's substitution
    assert_eq!(nested_spans("echo \"$(a \\) b)\" x"), [(5, 15)]);
    // the substitution's end, past an escaped `)` and a double-quoted string's escaped quote
    assert_eq!(substitution_end(&chars("$(a \\) b)"), 0), Some(8));
    assert_eq!(substitution_end(&chars("$(a \"x\\\"y\" b)"), 0), Some(12));
    // a double-quoted string nothing closes closes no substitution
    assert_eq!(substitution_end(&chars("$(a \"xy"), 0), None);
}

#[test]
fn an_escaped_character_that_hides_nothing_is_kept_with_its_backslash() {
    assert_eq!(assigned_word("a\\xb"), "a\\xb");
    assert_eq!(assigned_word("ab\\"), "ab\\");
}
