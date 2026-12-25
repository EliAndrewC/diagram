// Each rule the build enforces, one case a branch: what a note, an entry or a fragment that breaks it is told, and that the record's own
// forms pass.

use std::collections::{BTreeMap, BTreeSet};

use super::{entry_refusals, fragment_refusals, note_refusals, Keys, CANON_HOME};
use crate::sources::Entry;

fn entry(line: &str) -> Entry {
    Entry {
        cite: line.to_owned(),
        line: line.to_owned(),
        what: String::new(),
        why: String::new(),
        used: String::new(),
    }
}

fn registry() -> (BTreeSet<String>, BTreeMap<String, Entry>) {
    let canon: BTreeSet<String> = ["l7r-notes".to_owned()].into();
    let entries = BTreeMap::from([
        (
            "read-work".to_owned(),
            entry("A work (https://example.org/a) READ 2026-01-02"),
        ),
        (
            "unread-work".to_owned(),
            entry("A work, SUMMARY-ONLY (https://example.org/b)"),
        ),
        (
            "l7r-notes".to_owned(),
            entry(&format!(
                "The GM's notes, l7r.md ({CANON_HOME}l7r.md#a) READ 2026-01-01"
            )),
        ),
    ]);
    (canon, entries)
}

fn note(body: &str) -> Vec<String> {
    let (canon, entries) = registry();
    note_refusals(
        "p.html note n",
        body,
        &Keys {
            canon: &canon,
            entries: &entries,
        },
    )
}

const CITED: &str =
    r#"<a href="https://example.org/a/page-3"><code>read-work</code></a> - 「a passage」"#;

// Asserts CITATION_QUOTES_ITS_SOURCE.form_refused_at_build.
#[test]
fn the_record_s_own_forms_pass() {
    assert_eq!(note(CITED), Vec::<String>::new());
    let canon = r#"<a href="../SOURCES.html#l7r-notes"><code>l7r-notes</code></a> - 「canon」"#;
    assert_eq!(note(canon), Vec::<String>::new());
    let marked = r#"<a href="https://example.org/a"><code>read-work</code></a> - 「English」 (translated; <span class="orig">「日本語の原文」</span>)"#;
    assert_eq!(note(marked), Vec::<String>::new());
    let glossed = r#"<a href="https://example.org/a"><code>read-work</code></a> - 「the hongo (本郷) was the parent village」"#;
    assert_eq!(note(glossed), Vec::<String>::new());
    let absence = "no publicly readable source<!-- searched 2026-11-22 (a pass, <code>read-work</code> read): nothing -->";
    assert_eq!(note(absence), Vec::<String>::new());
    let settled = "no publicly readable source<!-- searched 2026-01-01: a; searched 2026-02-01: b; settled 2026-02-01 -->";
    assert_eq!(note(settled), Vec::<String>::new());
    assert_eq!(
        note("no source is owed: physical necessity"),
        Vec::<String>::new()
    );
}

// Asserts CITATION_QUOTES_ITS_SOURCE.form_refused_at_build.
#[test]
fn a_note_of_no_form_is_named_with_the_three_forms() {
    let refused = note("a sentence with no key");
    assert_eq!(refused.len(), 1);
    assert!(refused[0].starts_with("p.html note n: it is no citation"));
    let linked = note(
        r#"no publicly readable source<!-- searched 2026-01-01: x --> but <a href="https://x.org">this</a>"#,
    );
    assert!(linked[0].contains("an absence note carries no key and no link"));
}

// Asserts CITATION_QUOTES_ITS_SOURCE.form_refused_at_build.
#[test]
fn a_citation_quoting_nothing_is_refused() {
    let refused =
        note(r#"<a href="https://example.org/a"><code>read-work</code></a> - a paraphrase"#);
    assert_eq!(refused, vec!["p.html note n: a citation that quotes nothing - quote the passage it rests on, verbatim, in 「」 (doctrine row 2)"]);
}

// Asserts CITATION_QUOTES_ITS_SOURCE.form_refused_at_build.
#[test]
fn a_foreign_quotation_unmarked_is_refused() {
    let refused = note(
        r#"<a href="https://example.org/a"><code>read-work</code></a> - 「普通四〇〜六〇枚」"#,
    );
    assert_eq!(refused.len(), 1);
    assert!(refused[0].contains("「普通四〇〜六〇枚」 is quoted in its own language"));
}

// Asserts CITATION_QUOTES_ITS_SOURCE.form_refused_at_build.
#[test]
fn settled_takes_an_absence_note_and_two_dates() {
    let one = note("no publicly readable source<!-- searched 2026-01-01: a; searched 2026-01-01: b; settled 2026-01-01 -->");
    assert!(one[0].contains("settled after 1 dated search(es)"));
    let cited = note(&format!("{CITED} <!-- settled 2026-01-01 -->"));
    assert!(cited[0].contains("`settled` on a note that is not an absence note"));
}

// Asserts CITATION_QUOTES_ITS_SOURCE.form_refused_at_build.
#[test]
fn a_key_bare_or_linked_to_the_wrong_kind_of_target_is_refused() {
    let to_registry =
        note(r#"<a href="../SOURCES.html#read-work"><code>read-work</code></a> - 「x」"#);
    assert!(to_registry.iter().any(|r| r.contains(
        "`read-work` links to ../SOURCES.html#read-work - link it to https://example.org/a"
    )));
    let to_page = note(r#"<a href="https://example.org/b"><code>unread-work</code></a> - 「x」"#);
    assert!(to_page[0].contains("link it to ../SOURCES.html#unread-work"));
    let other = note(r#"<a href="../SOURCES.html#read-work"><code>unread-work</code></a> - 「x」"#);
    assert!(other
        .iter()
        .any(|r| r.contains("link it to ../SOURCES.html#unread-work")));
    let bare = note(&format!(
        "{CITED} as <code>unread-work</code> says, and <code>not-a-key</code>"
    ));
    assert_eq!(
        bare,
        vec![
            r#"p.html note n: `unread-work` is bare - write it `<a href="../SOURCES.html#unread-work"><code>unread-work</code></a>` (doctrine row 17)"#
        ]
    );
    let unknown = note(r#"<a href="https://x.org"><code>no-entry</code></a> - 「x」"#);
    assert_eq!(unknown, Vec::<String>::new());
}

// Asserts CITATION_QUOTES_ITS_SOURCE.form_refused_at_build.
#[test]
fn an_entry_with_no_url_or_read_date_is_refused() {
    let canon = BTreeSet::new();
    assert_eq!(
        entry_refusals("k", &entry("A (https://a.org) READ 2026-01-01"), &canon),
        Vec::<String>::new()
    );
    assert_eq!(
        entry_refusals("k", &entry("A, URL: none - lost"), &canon),
        Vec::<String>::new()
    );
    assert_eq!(
        entry_refusals(
            "k",
            &entry("A (https://a.org) WRITTEN 2026-10-02 from the page as saved"),
            &canon
        ),
        Vec::<String>::new()
    );
    let neither = entry_refusals("k", &entry("A work"), &canon);
    assert_eq!(neither.len(), 2, "{neither:?}");
    assert!(neither[0].contains("the registry entry `k`: its citation line holds no URL"));
    assert!(neither[1].contains("holds no READ date - add `<!-- READ <YYYY-MM-DD> -->`"));
    // An entry with no READ date is refused whatever its key. A read dated only by a commit and a page never opened both pass, since the
    // line says so.
    assert_eq!(
        entry_refusals("aric-land-history", &entry("A (https://a.org)"), &canon).len(),
        1
    );
    for said in [
        "A (https://a.org) READ by 2026-07-26, the date of c97ce3bb46, the commit that added the entry",
        "A (https://a.org) READ 2026-08, by 2026-08-28, the date of d119e29f9e",
        "A (https://a.org) unfetched: HTTP 403 on the one attempt",
    ] {
        let none = Vec::<String>::new();
        assert_eq!(entry_refusals("k", &entry(said), &canon), none, "{said}");
    }
}

// Asserts CITATION_QUOTES_ITS_SOURCE.form_refused_at_build.
#[test]
fn a_canon_entry_links_the_gm_s_notes_on_github() {
    let (canon, entries) = registry();
    assert_eq!(
        entry_refusals("l7r-notes", &entries["l7r-notes"], &canon),
        Vec::<String>::new()
    );
    let elsewhere = entry_refusals(
        "l7r-notes",
        &entry("l7r.md (https://elsewhere.org) READ 2026-01-01"),
        &canon,
    );
    assert_eq!(elsewhere.len(), 1);
    assert!(elsewhere[0].contains("a canon entry links the GM's notes on GitHub"));
}

// Asserts RECORD_PAGE_WRITTEN_FOR_READER.shape_refused_at_build.
#[test]
fn session_notes_shown_and_a_sources_roster_are_refused() {
    let ok = "<h3>Q</h3>\n<!-- Grounds: x; Evidence: y -->\n<p>Prose.</p>";
    assert_eq!(fragment_refusals("q.html", ok), Vec::<String>::new());
    let shown = fragment_refusals(
        "q.html",
        "<p>Grounds: x. Evidence: y.</p><p><strong>Sources:</strong> a, b</p>",
    );
    assert_eq!(shown.len(), 3, "{shown:?}");
    assert!(shown[0].starts_with("q.html: `Grounds:` is shown"));
    assert!(shown[1].starts_with("q.html: `Evidence:` is shown"));
    assert!(shown[2].starts_with("q.html: a `Sources:` roster"));
}

// Asserts RECORD_PAGE_WRITTEN_FOR_READER.shape_refused_at_build.
#[test]
fn an_intro_opens_the_question_once_and_cites_nothing() {
    let ok = r#"<h3>Q</h3><p class="intro">Why it matters.</p><p>Findings<sup class="fn" data-note="a"></sup>.</p>"#;
    assert_eq!(fragment_refusals("q.html", ok), Vec::<String>::new());
    let late = fragment_refusals(
        "q.html",
        r#"<p>First.</p><p class="intro">Late<sup class="fn" data-note="a"></sup>.</p><p class="intro">Again</p>"#,
    );
    assert_eq!(late.len(), 3, "{late:?}");
    assert!(late[0].contains("more than one intro"));
    assert!(late[1].contains("is not the question's first paragraph"));
    assert!(late[2].contains("the intro cites a note"));
    let div = fragment_refusals("q.html", r#"<div class="intro">x</div>"#);
    assert_eq!(
        div,
        vec![
            r#"q.html: an intro is written `<p class="intro">`, on a paragraph (doctrine row 46)"#
        ]
    );
    let unclosed = fragment_refusals("q.html", r#"<p class="intro">no end"#);
    assert_eq!(unclosed, Vec::<String>::new());
}
