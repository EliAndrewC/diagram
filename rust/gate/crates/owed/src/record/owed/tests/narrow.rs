// Reading only the questions a delta touched, against the base's marks, owes the same units as reading the whole record at both sides.

use std::collections::HashSet;
use std::path::Path;

use karo_maps_record::units::owed;

use crate::record::owed::{merge_base, read_at, read_questions, units, units_asked, units_in};
use crate::record::testkit::{edit_everything, held, NOTES, PAGE};
use karo_gate_core::ci::fixtures::{commit_all, git, put};
use karo_maps_record::units::Unit;

fn said(units: Vec<Unit>) -> Vec<(String, String, String, String)> {
    let mut out: Vec<_> = units
        .into_iter()
        .map(|u| (u.slug, u.occasion, u.fingerprint, u.reading))
        .collect();
    out.sort();
    out
}

// The record family's units of the tree (or of `head`), narrow and whole, equal; and their slugs.
fn same(root: &Path, head: Option<&str>) -> Vec<String> {
    let base = merge_base(root);
    let whole = owed(
        &read_at(root, head, None).unwrap(),
        &read_at(root, Some(&base), None).unwrap(),
    );
    let narrow = units(root, None, head, &["record"], "").unwrap();
    let narrow = said(narrow);
    assert_eq!(narrow, said(whole));
    narrow.into_iter().map(|u| u.0).collect()
}

// Asserts RECORD_CHECKS_OWED_BY_WORDS.words_compared.
#[test]
fn every_kind_of_edit_owes_what_the_whole_record_says() {
    let root = held("narrow-edits");
    assert!(same(&root, None).is_empty());
    edit_everything(&root);
    // a block and a note moved from 0094 to a new page owe nothing there, a new one does; a notes file that belongs to no question is
    // passed over
    let page = "<h2>Moved</h2>\n<p>A short way apart.<sup class=\"fn\" data-note=\"k\"></sup> More here.</p>\n<p>New words.</p>\n";
    put(&root, "research/questions/0096-moved.html", page);
    let note = "<ol>\n<li data-note=\"k\">\"a passage\" <a href=\"https://e.org/a\"><code>key-a</code></a></li>\n</ol>\n";
    put(&root, "research/questions/0096-moved.notes.html", note);
    put(&root, "research/questions/zz.notes.html", note);
    let slugs = same(&root, None);
    assert!(slugs.contains(&"quote-check:0096#unfootnoted".to_owned()));
    assert!(
        !slugs.contains(&"quote-check:0096#k".to_owned()),
        "{slugs:?}"
    );
    let head = commit_all(&root, "edits");
    assert_eq!(same(&root, Some(&head)), slugs);
}

// Asserts RECORD_CHECKS_OWED_BY_WORDS.words_compared.
#[test]
fn a_renumbered_page_and_one_git_does_not_compare_owe_what_the_whole_record_says() {
    let root = held("narrow-renumbered");
    let at = |n: &str| root.join("research/questions").join(n);
    // renumbered with its intro gone: judged against its old number's page
    std::fs::rename(at("0095-other.html"), at("0099-other.html")).unwrap();
    put(
        &root,
        "research/questions/0099-other.html",
        "<h2>Other</h2>\n<p>Body.</p>\n",
    );
    git(&root, &["update-index", "--assume-unchanged", PAGE]);
    let text = std::fs::read_to_string(root.join(PAGE)).unwrap();
    put(
        &root,
        PAGE,
        &text.replace("An unmarked claim.", "Another claim."),
    );
    let slugs = same(&root, None);
    assert_eq!(
        slugs,
        [
            "intro-check:0099",
            "quote-check:0094#unfootnoted",
            "record-format:0094"
        ]
    );
    // a page left as it was whose slug a new page bears is read beside it
    put(
        &root,
        "research/questions/0100-trade.html",
        "<h2>Trade</h2>\n<p>Body.</p>\n",
    );
    same(&root, None);
}

// Asserts RECORD_CHECKS_OWED_BY_WORDS.words_compared.
#[test]
fn a_base_file_the_tree_cannot_stand_for_is_read_of_git_and_let_go() {
    let root = held("narrow-crlf");
    let text = std::fs::read_to_string(root.join(NOTES)).unwrap();
    put(&root, NOTES, &text.replace('\n', "\r\n"));
    let base = commit_all(&root, "carriage returns");
    git(&root, &["update-ref", "refs/remotes/origin/main", &base]);
    put(
        &root,
        "research/questions/0095-other.html",
        "<h2>Other</h2>\n<p>Reworded.</p>\n",
    );
    let mut delta = crate::record::delta::Delta::new(&root);
    let found = units_in(&mut delta, None, None, &["record"], "").unwrap();
    assert!(!found.is_empty());
    // the touched page alone was kept
    assert_eq!(delta.blobs_asked(), 1);
    same(&root, None);
}

#[test]
fn the_questions_asked_for_are_read_and_no_other() {
    let root = held("narrow-questions");
    let asked = HashSet::from(["0094".to_owned()]);
    let base = merge_base(&root);
    for rev in [None, Some(base.as_str())] {
        let rec = read_questions(&root, rev, &asked).unwrap();
        let mut stems: Vec<&String> = rec.pages.iter().map(|(s, _)| s).collect();
        stems.sort();
        assert_eq!(stems, ["0094", "0094.drawing"]);
        assert!(rec.notes.contains("0094") && rec.sources.iter().next().is_none());
    }
}

#[test]
fn one_question_s_units_are_the_whole_listing_s_of_it() {
    let root = held("narrow-asked");
    edit_everything(&root);
    let every = units(&root, None, None, &["record", "translation"], "").unwrap();
    for q in ["0094", "0095", "0400"] {
        let of = |rows: Vec<Unit>| {
            said(
                rows.into_iter()
                    .filter(|u| karo_maps_record::units::question(u.subject()) == q)
                    .collect(),
            )
        };
        let asked = HashSet::from([q.to_owned()]);
        let narrow = units_asked(&root, &["record", "translation"], &asked).unwrap();
        assert_eq!(of(narrow), of(every.clone()), "{q}");
    }
}
