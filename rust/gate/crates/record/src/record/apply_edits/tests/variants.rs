// A round's EDIT that changes nothing but a punctuation mark for its own variant (an ideographic comma for a full-width one, a
// full-width stop for an ideographic one) settles every unit it alone moved that was answered at the words before it, since it
// changes no word a check reads.

use karo_gate_core::ci::fixtures::put;
use karo_gate_core::record::testkit::{edit_everything, held as record, NOTES};

use super::{assemblable, edit, run};
use crate::record::owed::{self, answers};

const ORIGINALS: &str = "research/questions/0094-trade.originals.html";
const COMMA: &str =
    "<ol><li data-orig=\"o1\">\u{300c}\u{57a3}\u{6839}\u{3001}\u{306e}\u{5916}\u{300d}</li></ol>\n";

// A record whose note `t` quotes an original carrying an ideographic comma, every owed unit answered at its words now.
fn answered_all(tag: &str) -> (karo_os::tempdir::TempDir, std::path::PathBuf) {
    let root = record(tag);
    edit_everything(&root);
    assemblable(&root);
    put(&root, ORIGINALS, COMMA);
    let store = answers::store_in(&karo_text::env::Rooted::with(&*root, &[]));
    for u in owed::units(&root, None, None, &owed::FAMILIES, "").unwrap() {
        answers::write_answer(&store, &u.slug, &u.fingerprint, "0 findings", None).unwrap();
    }
    (root, store)
}

#[test]
fn a_punctuation_variant_edit_settles_every_unit_it_alone_moved() {
    // Asserts QUOTE_CHECK_SETTLED_BY_OTHER_FIX.variant_settles.
    let (root, store) = answered_all("apply-edits-variant");
    let fixed = COMMA.replace('\u{3001}', "\u{ff0c}");
    let said = run(
        &root,
        &format!(
            "source-reader: 1 claim - 1 READ\n{}",
            edit(ORIGINALS, COMMA.trim_end(), Some(fixed.trim_end()))
        ),
        &[],
    );
    assert_eq!(said.code, 0, "{}", said.stdout);
    let owed_now: Vec<String> = owed::units(&root, None, None, &owed::FAMILIES, "")
        .unwrap()
        .into_iter()
        .filter(|u| !answers::answered(&store, &u.slug, &u.fingerprint, ""))
        .map(|u| u.slug)
        .collect();
    // the round's own unit, answered before, settles with its answer; nothing else is owed again
    assert!(owed_now.is_empty(), "{owed_now:?} {}", said.stdout);
}

#[test]
fn a_word_changed_beside_a_comma_is_still_a_fact() {
    // Asserts QUOTE_CHECK_SETTLED_BY_OTHER_FIX.variant_settles.
    let (root, store) = answered_all("apply-edits-not-variant");
    let fixed = COMMA
        .replace('\u{3001}', "\u{ff0c}")
        .replace('\u{5916}', "\u{5185}");
    let said = run(
        &root,
        &format!(
            "source-reader: 1 claim - 1 READ\n{}",
            edit(ORIGINALS, COMMA.trim_end(), Some(fixed.trim_end()))
        ),
        &[],
    );
    assert_eq!(said.code, 0, "{}", said.stdout);
    let qc = owed::units(&root, None, None, &owed::FAMILIES, "")
        .unwrap()
        .into_iter()
        .find(|u| u.slug == "quote-check:0094#t")
        .unwrap();
    assert!(
        !answers::answered(&store, &qc.slug, &qc.fingerprint, ""),
        "{}",
        said.stdout
    );
}

#[test]
fn a_variant_is_a_mark_for_its_own_mark() {
    // Asserts QUOTE_CHECK_SETTLED_BY_OTHER_FIX.variant_settles.
    use super::super::round::punctuation_variant as variant;
    assert!(variant("a\u{3001}b\u{3002}", "a\u{ff0c}b\u{ff0e}"));
    assert!(variant("a\u{3000}b\u{ff1a}", "a b:"));
    // a comma into a stop, a mark added, a full-width letter and nothing changed are no variants
    assert!(!variant("a\u{3001}b", "a\u{3002}b"));
    assert!(!variant("ab", "a\u{3001}b"));
    assert!(!variant("\u{ff21}", "A"));
    assert!(!variant("a,", "a,"));
}

#[test]
fn a_variant_swapped_inside_a_link_moves_it_and_does_not_settle() {
    // Asserts QUOTE_CHECK_SETTLED_BY_OTHER_FIX.variant_settles.
    let root = record("apply-edits-variant-link");
    edit_everything(&root);
    assemblable(&root);
    let notes = std::fs::read_to_string(root.join(NOTES)).unwrap();
    let was = notes
        .lines()
        .find(|l| l.contains("data-note=\"n\""))
        .unwrap()
        .to_owned();
    let line = was
        .replace("https://e.org/n", "https://e.org/n,1")
        .replace("</li>", " Pages 3, 4.</li>");
    put(&root, NOTES, &notes.replace(&was, &line));
    let store = answers::store_in(&karo_text::env::Rooted::with(&*root, &[]));
    for u in owed::units(&root, None, None, &owed::FAMILIES, "").unwrap() {
        answers::write_answer(&store, &u.slug, &u.fingerprint, "0 findings", None).unwrap();
    }
    let said = run(
        &root,
        &format!(
            "source-reader: 1 claim - 1 READ\n{}",
            edit(NOTES, &line, Some(&line.replace(',', "\u{ff0c}")))
        ),
        &[],
    );
    assert!(
        said.stdout
            .contains("quote-check:0094#n: still owed - its link"),
        "{}",
        said.stdout
    );
}
