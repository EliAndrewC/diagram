// The works a question cites and what kind of note each is (feature 449 T148): `expected.json` holds HEAD's `citations.py` on the same
// bodies (the T148 scratch's `pycite.py`); the works block is pinned through the site's cases (`record/site/cases.json`).

use std::collections::BTreeSet;

use serde_json::Value;

use super::{cited_keys, footnote_form, grounds_reasons, is_settled};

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
}

// The record's own absence forms (496 T26): a word on the pass or a second date before the colon, a key or link named in the search's
// comment alone; a search that says nothing of what was tried stays of no form.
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
