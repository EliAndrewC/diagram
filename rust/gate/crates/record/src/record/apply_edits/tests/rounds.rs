// The round's settling: a reply that names no check, a round whose units cannot be read, an edit found applied by hand, and each
// unit the blocks alone moved, settled or still owed.
//
// Each is a test on a record of its own, because a round with EDITs runs many git processes and one test of them all takes longer
// than the tenth of a second a test may. A part starts from the files as the parts before it left them, written where it needs
// them.

use std::path::Path;

use karo_gate_core::record::testkit::{edit_everything, held as record, NOTES, PAGE, WELL};

use super::super::cli;
use super::{assemblable, edit, page, run};
use crate::record::owed::{self, answers};
use karo_maps_record::units;

const KYAKHTA: &str =
    "<p>A short distance apart.<sup class=\"fn\" data-note=\"k\"></sup> More here, now.</p>";

// A record with every kind of owed edit in its working tree, and the page's line the round tests edit.
fn edited(tag: &str) -> (karo_os::tempdir::TempDir, String, String) {
    let root = record(tag);
    edit_everything(&root);
    let current = page(&root);
    let old = current
        .lines()
        .find(|l| l.contains("A short distance apart"))
        .unwrap()
        .to_owned();
    (root, current, old)
}

#[test]
fn a_round_settles_and_a_reply_with_no_check_says_so() {
    let (root, _, old) = edited("apply-edits-round");
    let none = run(
        &root,
        &format!(
            "a reply with no counts line\n{}",
            edit(PAGE, &old, Some(KYAKHTA))
        ),
        &[],
    );
    assert!(none
        .stdout
        .contains("apply-edits: the reply names no check, so the units it answered stay owed"));
    let back = run(
        &root,
        &format!(
            "quote-check: 0094 - 1 finding\n{}",
            edit(PAGE, KYAKHTA, Some(&old))
        ),
        &[],
    );
    assert!(
        back.stdout
            .contains("apply-edits: the quote-check round's own EDITs, applied verbatim:"),
        "{}",
        back.stdout
    );
}

#[test]
fn a_round_whose_units_cannot_be_read_says_so_and_its_edits_stand() {
    let (root, _, old) = edited("apply-edits-unread");
    // a record-format round reads the prepass, which needs the registry assembled; this record's has no front matter
    let unread = run(
        &root,
        &format!(
            "record-format: 0094 - 1 finding\n{}",
            edit(PAGE, &old, Some(KYAKHTA))
        ),
        &[],
    );
    assert!(
        unread
            .stdout
            .contains("apply-edits: could not read the round's units (RecordError: "),
        "{}",
        unread.stdout
    );
    let notes = std::fs::read_to_string(root.join(NOTES)).unwrap();
    let note_line = notes
        .lines()
        .find(|l| l.contains("data-note=\"n\""))
        .unwrap()
        .to_owned();
    let moved = run(
        &root,
        &format!(
            "record-format: 0094 - 1\n{}",
            edit(NOTES, &note_line, Some(&note_line.replace("<li", "<li  ")))
        ),
        &[],
    );
    assert_eq!(moved.code, 0, "{}", moved.stdout);
}

#[test]
fn an_edit_found_applied_by_hand_is_settled_through_its_reply() {
    // Asserts RECORD_CHECKS_OWED_BY_WORDS.own_edits_settle.
    let (root, current, old) = edited("apply-edits-hand");
    std::fs::write(root.join(PAGE), current.replace(&old, KYAKHTA)).unwrap();
    let hand = run(
        &root,
        &format!("quote-check: 0094 - 1\n{}", edit(PAGE, &old, Some(KYAKHTA))),
        &[],
    );
    assert!(hand
        .stdout
        .contains("found applied by hand - settled through its reply"));
}

#[test]
fn a_skipped_block_the_refused_command_lines_and_a_tree_that_is_no_repository() {
    let (root, current, old) = edited("apply-edits-skip");
    let skipped = run(
        &root,
        &format!("quote-check: x\n{}", edit(PAGE, "no such", Some("x"))),
        &["--skip", "1"],
    );
    assert!(skipped.stdout.contains("  1. skipped (--skip)"));
    assert_eq!(run(&root, "quote-check: x\n", &[]).code, 2);
    assert_eq!(
        run(
            &root,
            &format!("quote-check: x\n{}", edit(PAGE, "a", Some("b"))),
            &["--skip", "1,x"]
        )
        .code,
        1
    );
    assert_eq!(cli(&["none.md".to_owned()], &root).code, 1);
    assert_eq!(cli(&[], &root).code, 2);
    assert_eq!(cli(&["r".to_owned(), "--bogus".to_owned()], &root).code, 2);
    std::fs::write(root.join(PAGE), current.replace(&old, KYAKHTA)).unwrap();
    std::fs::remove_dir_all(root.join(".git")).unwrap();
    let plain = run(
        &root,
        &format!("quote-check: 0094\n{}", edit(PAGE, KYAKHTA, Some(&old))),
        &[],
    );
    assert!(!plain.stdout.contains("round's own EDITs"));
}

// A record with every kind of owed edit and an assembled registry, and its answer store.
fn settling(tag: &str) -> (karo_os::tempdir::TempDir, std::path::PathBuf) {
    let root = record(tag);
    edit_everything(&root);
    assemblable(&root);
    let store = answers::store_in(&karo_text::env::Rooted::with(&*root, &[]));
    (root, store)
}

// Every note line of the notes with " Grounds: more." added, as the record-format round of
// `a_round_settles_another_check_s_quote_but_not_a_word_its_prepass_now_raises` leaves them.
fn grounds(root: &Path) -> String {
    std::fs::read_to_string(root.join(NOTES))
        .unwrap()
        .lines()
        .filter(|l| l.starts_with("<li"))
        .map(|l| edit(NOTES, l, Some(&l.replace("</li>", " Grounds: more.</li>"))))
        .collect()
}

// The notes as that round leaves them, written by hand.
fn with_grounds(root: &Path) {
    let notes = std::fs::read_to_string(root.join(NOTES)).unwrap();
    let grounded: String = notes
        .lines()
        .map(|l| {
            if l.starts_with("<li") {
                l.replace("</li>", " Grounds: more.</li>")
            } else {
                l.to_owned()
            }
        })
        .fold(String::new(), |all, l| all + &l + "\n");
    std::fs::write(root.join(NOTES), grounded).unwrap();
}

#[test]
fn a_round_settles_what_its_blocks_alone_moved() {
    // Asserts RECORD_CHECKS_OWED_BY_WORDS.own_edits_settle.
    let (root, store) = settling("apply-edits-settle");
    let research: Vec<(String, String)> =
        owed::fingerprints(&root, &["modal-accuracy".to_owned()]).unwrap();
    for (slug, fp) in &research {
        answers::write_answer(&store, slug, fp, "1 finding", None).unwrap();
    }
    let depiction = run(
        &root,
        &format!(
            "modal-depiction: well - 1 finding\n{}",
            edit(WELL, "It is deep.", Some("It is very deep."))
        ),
        &[],
    );
    assert!(depiction.stdout.contains("modal-accuracy:hamlet/well: settled with its answer - the modal-depiction round's blocks alone moved it (it runs before them)"), "{}", depiction.stdout);
    assert!(depiction.stdout.contains(
        "modal-gaps:hamlet/well: still owed - not answered at the words before these blocks"
    ));
}

#[test]
fn a_round_settles_another_check_s_quote_but_not_a_word_its_prepass_now_raises() {
    // Asserts QUOTE_CHECK_SETTLED_BY_OTHER_FIX.other_fix_settles.
    let (root, store) = settling("apply-edits-grounds");
    // The first owed quote-check unit, `0094#k`, is answered at a fingerprint read from the record as the round reads it.
    // Reading everything owed would give the same one, but takes nine git processes and would bring the test to its time
    // limit.
    let rec = owed::read_at(&root, None, Some(&std::collections::HashSet::new())).unwrap();
    let k = "quote-check:0094#k";
    answers::write_answer(&store, k, &units::fingerprint(&rec, k), "0 findings", None).unwrap();
    let blocks = grounds(&root);
    let format = run(
        &root,
        &format!(
            "record-format: 0094 - 2 findings\n{blocks}{}",
            edit(PAGE, "More here.", Some("More here. Grounds: added."))
        ),
        &[],
    );
    assert!(format.stdout.contains("record-format:0094: still owed - its prepass now raises Grounds:, added, grounds, which the round never ruled on"), "{}", format.stdout);
    assert!(format.stdout.contains(
        "quote-check:0094#k: settled - another check's fix, outside its link, its quotation and its claim"
    ));
    assert!(format.stdout.contains(
        "quote-check:0094#n: still owed - not answered at the words before these blocks"
    ));
}

#[test]
fn a_round_raising_no_new_word_settles_when_it_is_recorded() {
    // Asserts RECORD_CHECKS_OWED_BY_WORDS.own_edits_settle.
    let (root, _) = settling("apply-edits-calm");
    with_grounds(&root);
    let grounded = page(&root).replace("More here.", "More here. Grounds: added.");
    std::fs::write(root.join(PAGE), grounded).unwrap();
    let calm = run(
        &root,
        &format!(
            "record-format: 0094 - 1\n{}",
            edit(PAGE, "More here. Grounds: added.", Some("More here."))
        ),
        &[],
    );
    assert!(
        calm.stdout
            .contains("record-format:0094: settles when `make record-checked` records this round"),
        "{}",
        calm.stdout
    );
}

#[test]
fn a_round_whose_answer_stands_at_the_words_before_its_blocks_settles_with_it() {
    // Asserts RECORD_CHECKS_OWED_BY_WORDS.own_edits_settle.
    let (root, store) = settling("apply-edits-answered");
    with_grounds(&root);
    // the one owed record-format unit, answered at its fingerprint read the same way
    let rec = owed::read_at(&root, None, Some(&std::collections::HashSet::new())).unwrap();
    let unit = "record-format:0094";
    answers::write_answer(
        &store,
        unit,
        &units::fingerprint(&rec, unit),
        "1 finding",
        None,
    )
    .unwrap();
    let answered = run(
        &root,
        &format!(
            "record-format: 0094 - 1\n{}",
            edit(PAGE, "More here.", Some("Here."))
        ),
        &[],
    );
    assert!(
        answered
            .stdout
            .contains("record-format:0094: settled with its answered round"),
        "{}",
        answered.stdout
    );
}

#[test]
fn a_quote_whose_quotation_moved_stays_owed() {
    // Asserts QUOTE_CHECK_SETTLED_BY_OTHER_FIX.quotation_and_claim.
    let (root, _) = settling("apply-edits-inside");
    with_grounds(&root);
    let inside: String = std::fs::read_to_string(root.join(NOTES))
        .unwrap()
        .lines()
        .filter(|l| l.contains("data-note=\"n\""))
        .map(|l| edit(NOTES, l, Some(&l.replace("\"new\"", "\"newer\""))))
        .collect();
    let moved = run(&root, &format!("intro-check: 0094 - 1\n{inside}"), &[]);
    assert!(
        moved.stdout.contains(
            "quote-check:0094#n: still owed - its link, its quotation or its claim changed"
        ),
        "{}",
        moved.stdout
    );
}

// A record whose note `n` is quote-checked as it stands, its quotation key kept, and the note's own line.
fn note_checked(tag: &str) -> (karo_os::tempdir::TempDir, std::path::PathBuf, String) {
    let (root, store) = settling(tag);
    let slug = "quote-check:0094#n".to_owned();
    let unit = owed::units(&root, None, None, &owed::FAMILIES, "")
        .unwrap()
        .into_iter()
        .find(|u| u.slug == slug)
        .unwrap();
    answers::write_answer(&store, &slug, &unit.fingerprint, "0 findings", None).unwrap();
    let keys = answers::quotation_keys(&root, None, std::slice::from_ref(&slug)).unwrap();
    answers::keep_reading(&store, &slug, &keys[&slug], "qkeys").unwrap();
    let line = std::fs::read_to_string(root.join(NOTES))
        .unwrap()
        .lines()
        .find(|l| l.contains("data-note=\"n\""))
        .unwrap()
        .to_owned();
    (root, store, line)
}

#[test]
fn a_quote_whose_link_moved_under_the_same_source_stays_owed() {
    // Asserts QUOTE_CHECK_SETTLED_BY_OTHER_FIX.quotation_and_claim.
    let (root, _, line) = note_checked("apply-edits-link");
    let moved = line
        .replace("https://e.org/n", "https://e.org/elsewhere")
        .replace("</li>", " Page 3.</li>");
    let said = run(
        &root,
        &format!(
            "source-reader: 1 claim - 1 READ\n{}",
            edit(NOTES, &line, Some(&moved))
        ),
        &[],
    );
    assert!(
        said.stdout.contains(
            "quote-check:0094#n: still owed - its link, its quotation or its claim changed"
        ),
        "{}",
        said.stdout
    );
}

#[test]
fn a_link_moved_by_hand_since_the_answer_is_not_settled_by_a_later_round() {
    // Asserts QUOTE_CHECK_SETTLED_BY_OTHER_FIX.other_fix_settles.
    for by_hand in [false, true] {
        let (root, _, line) = note_checked("apply-edits-link-by-hand");
        let mut stands = line.clone();
        if by_hand {
            stands = line.replace("https://e.org/n", "https://e.org/elsewhere");
            let notes = std::fs::read_to_string(root.join(NOTES)).unwrap();
            std::fs::write(root.join(NOTES), notes.replace(&line, &stands)).unwrap();
        }
        let located = stands.replace("</li>", " Page 3.</li>");
        let said = run(
            &root,
            &format!(
                "source-reader: 1 claim - 1 READ\n{}",
                edit(NOTES, &stands, Some(&located))
            ),
            &[],
        );
        let want = if by_hand {
            "quote-check:0094#n: still owed - not answered at the words before these blocks"
        } else {
            "quote-check:0094#n: settled - another check's fix"
        };
        assert!(said.stdout.contains(want), "{by_hand} {}", said.stdout);
    }
}

// Whether note `n`'s quote-check stands answered in the tree now.
fn note_stands(root: &Path, store: &Path) -> bool {
    owed::units(root, None, None, &owed::FAMILIES, "")
        .unwrap()
        .iter()
        .find(|u| u.slug == "quote-check:0094#n")
        .is_some_and(|u| answers::stands(store, u))
}

#[test]
fn a_quote_check_round_s_own_edit_of_a_link_settles_and_a_move_by_hand_does_not() {
    // Asserts RECORD_CHECKS_OWED_BY_WORDS.own_edits_settle.
    for by_hand in [false, true] {
        let (root, store, line) = note_checked("apply-edits-own-link");
        let mut stands = line.clone();
        if by_hand {
            stands = line.replace("https://e.org/n", "https://e.org/hand");
            let notes = std::fs::read_to_string(root.join(NOTES)).unwrap();
            std::fs::write(root.join(NOTES), notes.replace(&line, &stands)).unwrap();
        }
        assert_eq!(note_stands(&root, &store), !by_hand);
        let page = if by_hand { "hand" } else { "n" };
        let moved = stands.replace(&format!("https://e.org/{page}"), "https://e.org/elsewhere");
        let block = edit(NOTES, &stands, Some(&moved));
        let said = run(&root, &format!("quote-check: 0094 - 1\n{block}"), &[]);
        let want = if by_hand {
            "quote-check:0094#n: settles when `make record-checked` records this round"
        } else {
            "quote-check:0094#n: settled with its answered round"
        };
        assert!(said.stdout.contains(want), "{by_hand} {}", said.stdout);
        assert_eq!(note_stands(&root, &store), !by_hand, "{by_hand}");
        let kept = answers::read_answer(&store, "quote-check:0094#n");
        assert_eq!(kept.contains_key("link_settles"), by_hand);
    }
}
