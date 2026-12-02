//! The bind scan's own readers, each branch on a text written here (lane-74's fix-up r118: the walk's tests reached none of these).

use super::{flat, stands, substitution};

#[test]
fn a_substitution_ends_where_bash_ends_it() {
    // a backtick's, past an escaped backtick; unclosed, none
    assert_eq!(substitution("`a\\`b` x", 0), Some(6));
    assert_eq!(substitution("`abc", 0), None);
    // arithmetic is none of them
    assert_eq!(substitution("$((1))", 0), None);
    // a `$(...)`: a `)` in single quotes closes nothing, a nested pair is counted; unclosed, none
    assert_eq!(substitution("$(echo ')' x) y", 0), Some(13));
    assert_eq!(substitution("$(x (a) b) y", 0), Some(10));
    assert_eq!(substitution("$(abc", 0), None);
    // a `${...}`: an escape is skipped, a nested `${` may assign
    assert_eq!(substitution("${a\\}b} y", 0), Some(7));
    assert_eq!(substitution("${a${b}}", 0), None);
}

#[test]
fn a_stretch_is_flat_until_something_may_assign() {
    let flat_at = |text: &str| flat(text, &stands(text), 0, text.len(), "D");
    assert!(!flat_at("${a${b}} x"));
    assert!(!flat_at("{ D=x; } y"));
    assert!(flat_at("{ E=x; } y"));
}

/// 467 T41's element reader: a `do`, `then` or `else` that ends a longer word (`undo`) opens no command, so the match it starts is
/// tried again a character on, and finds nothing there; one that stands alone does.
#[test]
fn an_element_after_a_word_ending_in_do_is_no_assignment() {
    assert!(super::elements("echo undo D[0]=/x").is_empty());
    assert_eq!(
        super::elements("for i in a; do D[0]=/x"),
        vec![("D".to_owned(), 15)]
    );
}
