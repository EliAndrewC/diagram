// `expected.json` holds the answers a separate Python implementation gave for its note bodies; the works block is pinned through the site's
// cases (`record/site/cases.json`).

use std::collections::BTreeSet;

use serde_json::Value;

use super::{cited_keys, footnote_form, grounds_reasons, is_settled};

// Asserts CITATION_QUOTES_ITS_SOURCE.form_refused_at_build.
#[test]
fn every_note_is_classified_as_the_python_classified_it() {
    let rows: Vec<Value> = serde_json::from_str(include_str!("expected.json")).unwrap();
    let canon: BTreeSet<String> = ["l7r-notes".to_owned()].into();
    assert_eq!(rows.len(), 19);
    for row in rows {
        let body = row[0].as_str().unwrap();
        assert_eq!(footnote_form(body, &canon).as_deref(), row[1].as_str());
        let reasons: Vec<&str> = row[2]
            .as_array()
            .unwrap()
            .iter()
            .map(|r| r.as_str().unwrap())
            .collect();
        assert_eq!(grounds_reasons(body), reasons, "{body}");
        assert_eq!(is_settled(body), row[3].as_bool().unwrap(), "{body}");
    }
}

#[test]
fn the_keys_in_order_of_first_citation() {
    let bodies = [
        "<a href=\"x\"><code>b</code></a> <a href=\"y\"><code>a</code></a>",
        "<a href=\"z\"><code>b</code></a> <a href=\"z\"><code>Bad</code></a>",
    ];
    assert_eq!(cited_keys(bodies), ["b", "a"]);
    // a key only a comment names is cited by no reader's note
    let hidden = ["<!-- <a href=\"x\"><code>c</code></a> --><a href=\"y\"><code>a</code></a>"];
    assert_eq!(cited_keys(hidden), ["a"]);
}

// The record's own forms of an absence note: a word on the pass or a second date before the colon, a key or link named in the search's
// comment alone. A search that does not say what was tried stays of no form.
// Asserts CITATION_QUOTES_ITS_SOURCE.form_refused_at_build.
#[test]
fn an_absence_note_s_search_may_name_its_pass_and_its_keys() {
    let canon = BTreeSet::new();
    for body in [
        "no publicly readable source<!-- searched 2026-11-22 (research pass t348): six archive batches -->",
        "no publicly readable source<!-- searched 2026-12-06 and 2026-12-07: make research-search -->",
        "no publicly readable source<!-- searched 2026-09-27: the page (<code>omori-jinya</code>, <a href=\"https://x.org\">x</a>) --> none",
    ] {
        assert_eq!(footnote_form(body, &canon).as_deref(), Some("absence"), "{body}");
    }
    let silent = "no publicly readable source<!-- searched 2026-09-28 --> nothing";
    assert_eq!(footnote_form(silent, &canon), None);
    let shown = "no publicly readable source<!-- searched 2026-09-27: x --> but <a href=\"https://x.org\">this</a>";
    assert_eq!(
        footnote_form(shown, &canon).as_deref(),
        Some("an absence note carries no key and no link")
    );
}

// Catches a note classed by a linked key that only its comment holds, which no reader sees.
// Asserts CITATION_QUOTES_ITS_SOURCE.form_refused_at_build.
#[test]
fn a_key_only_a_comment_links_makes_no_citation() {
    let canon = BTreeSet::new();
    let hidden = "see there <!-- <a href=\"https://x.org\"><code>src-a</code></a> -->";
    assert_eq!(footnote_form(hidden, &canon), None);
    // the shown link is the one judged, not a commented one before it
    let both = "<!-- <a href=\"x.html\"><code>b</code></a> --><a href=\"https://x.org\"><code>a</code></a> \"q\"";
    assert_eq!(footnote_form(both, &canon).as_deref(), Some("citation"));
}
