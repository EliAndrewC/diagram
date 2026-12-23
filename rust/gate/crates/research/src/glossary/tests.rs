// The glossary as the record reads it (feature 449 T148): its script's bytes are HEAD's `record_glossary_js` on the same terms
// (`source/expected.json`, checked in `source/tests.rs`); here, what `glossary.py`'s import refused.

use super::{load, unused, Term};
use crate::fixture::put;
use l7r_gate_core::checks::scratch;

#[test]
fn a_glossary_the_import_could_not_build_is_refused() {
    let d = scratch("glossary-load");
    let at = "l7r/diagram/interactive/assets/glossary.json";
    for (text, kind, message) in [
        (
            "[1]",
            "AttributeError",
            "'list' object has no attribute 'items'",
        ),
        ("{\"a\": {\"def\": 1}}", "KeyError", "'variants'"),
        ("{\"a\": {\"variants\": []}}", "KeyError", "'def'"),
        (
            "{\"a\": {\"variants\": [1], \"def\": 1}}",
            "TypeError",
            "a glossary variant is text",
        ),
        (
            "{\"a\": {\"variants\": \"ab\", \"def\": 1}}",
            "TypeError",
            "a glossary variant is text",
        ),
    ] {
        put(&d, at, text);
        let e = load(&d).unwrap_err();
        assert_eq!((e.kind, e.message.as_str()), (kind, message), "{text}");
    }
    put(
        &d,
        at,
        "{\"a\": {\"variants\": [], \"def\": 1, \"cased\": 0}}",
    );
    assert!(!load(&d).unwrap()[0].cased);
}

// A term is used where a variant stands as a whole word: a cased one as written, any other in any case (496 T26).
#[test]
fn a_term_nothing_uses_is_named() {
    let term = |name: &str, variants: &[&str], cased: bool| Term {
        term: name.to_owned(),
        variants: variants.iter().map(|v| (*v).to_owned()).collect(),
        definition: serde_json::Value::Null,
        cased,
    };
    let terms = [
        term("bund", &["bund", "embankment"], false),
        term("ochiba", &["ochiba"], true),
        term("ri", &["ri"], false),
        term("empty", &[""], false),
    ];
    let corpus = "The bundle sat on an EMBANKMENT by Ochiba; a ri, then three.";
    assert_eq!(unused(&terms, corpus), ["ochiba", "empty"]);
    assert_eq!(unused(&terms, "ochiba, bund and ri"), ["empty"]);
    assert_eq!(unused(&terms[2..3], "rice and ri"), Vec::<String>::new());
    assert_eq!(unused(&terms[2..3], "rice"), ["ri"]);
    // a phrase, one opening on a mark, one inside a longer word before it stands whole, and one of marks alone
    let terms = [
        term("head race", &["head race"], false),
        term("-ji", &["-ji"], false),
        term("dS/m", &["dS/m"], true),
        term("marks", &["--"], false),
    ];
    let whole = "Heads, head-race, a HEAD RACE. x-ji, then \u{e9} -ji; 4 dS/m -- done";
    assert_eq!(unused(&terms, whole), ["marks"]);
    let parts = "head raced, x-ji -jin, ds/m dS/mm, -";
    assert_eq!(unused(&terms, parts), ["head race", "-ji", "dS/m", "marks"]);
    assert_eq!(unused(&terms[1..2], "ji"), ["-ji"]);
}
