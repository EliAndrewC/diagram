// The answer modes of `record record-owed` on a scratch record, refused and recorded. Each test answers on a record of its own, since
// one record answering every mode in turn runs past the tenth of a second a test is held to.

use std::collections::HashSet;

use super::super::answers::{
    bundle_less_refusal, fixed_answer, keep_reading, note_read, read_answer, settle_note, stands,
    store, write_answer,
};
use super::run;
use crate::record::testkit::{edit_everything, held, NOTES};
use karo_gate_core::ci::fixtures::put;
use karo_maps_record::units::Unit;

// A record-format answer is refused without its result, a bundle or a reason and recorded with them, and an answer matching no owed
// unit records nothing.
// Asserts RECORD_CHECKS_OWED_BY_WORDS.answer_at_words_read.
#[test]
fn answers_are_recorded_and_refused_as_the_python_did() {
    let root = held("owed-answers");
    edit_everything(&root);
    assert_eq!(run(&root, &["--answer", "record-format"]).code, 2);
    assert!(run(
        &root,
        &["--answer", "record-format", "--result", "r", "--q", "94"]
    )
    .stderr
    .contains("REFUSED - a record-format answer without BUNDLE="));
    assert!(run(
        &root,
        &[
            "--answer",
            "record-format",
            "--result",
            "r",
            "--q",
            "94",
            "--reason",
            "x"
        ]
    )
    .stderr
    .contains("REASON needs two words"));
    let ok = run(
        &root,
        &[
            "--answer",
            "record-format",
            "--result",
            "3 of 3",
            "--q",
            "94",
            "--reason",
            "a stated reason",
        ],
    );
    assert!(
        ok.code == 0
            && ok
                .stdout
                .contains("record-checked: 1 unit(s) answered - record-format:0094")
    );
    assert!(!root.join("dev/bypass-log").exists());
    assert!(
        std::fs::read_dir(karo_records::records::log_dir(&root, "bypass-log"))
            .unwrap()
            .next()
            .is_some()
    );
    assert_eq!(
        run(
            &root,
            &[
                "--answer",
                "intro-check",
                "--result",
                "r",
                "--q",
                "1",
                "--reason",
                "nothing owed here"
            ]
        )
        .code,
        3
    );
}

// A source-reader answer needs its reply, keeps what it read and quoted, and files what the reply found outside the change.
// Asserts RECORD_CHECKS_OWED_BY_WORDS.answer_stands.
#[test]
fn a_source_reader_answer_keeps_its_reply_and_files_what_is_outside_the_change() {
    let root = held("owed-answers-reader");
    edit_everything(&root);
    let sr = run(
        &root,
        &[
            "--answer",
            "source-reader",
            "--result",
            "READ",
            "--q",
            "94",
            "--notes",
            "n",
            "--reply",
            &root.join("reply.md").to_string_lossy(),
        ],
    );
    assert_eq!(sr.code, 1);
    put(&root, "reply.md", "source-reader: 1\n\u{300c}more\u{300d} \u{300c}x\u{300d}\n## OUTSIDE THE CHANGE\n- `a.html` | b | c | effect: page - d\n- no row\n# end\n");
    let sr = run(
        &root,
        &[
            "--answer",
            "source-reader",
            "--result",
            "READ",
            "--q",
            "94",
            "--notes",
            "n",
            "--reply",
            &root.join("reply.md").to_string_lossy(),
        ],
    );
    assert!(
        sr.stdout
            .contains("filed, not fixed - a.html | b | c | effect: page - d")
            && sr.code == 0
    );
    let rec = read_answer(&store(&root), "source-reader:0094#n");
    assert!(
        rec.contains_key("passages")
            && rec.contains_key("reply_quotes")
            && rec.contains_key("readings")
    );
}

// An answer with a bundle answers the units its manifest names, given its directory or the manifest itself, and a bundle that is not
// there is refused.
// Asserts RECORD_CHECKS_OWED_BY_WORDS.answer_at_words_read.
#[test]
fn a_bundle_answers_the_units_its_manifest_names() {
    let root = held("owed-answers-bundle");
    edit_everything(&root);
    let bundle = root.join("bundle");
    std::fs::create_dir_all(&bundle).unwrap();
    put(&root, "bundle/MANIFEST.md", &format!("unit: quote-check:0094#k ffffffffffffffff\nunit: cart yard:x 0123\nunit: record-format:0095 abc\npage: {} {}\n", "research/questions/0094-trade.html", "a".repeat(40)));
    let qc = run(
        &root,
        &[
            "--answer",
            "quote-check",
            "--result",
            "V",
            "--bundle",
            &bundle.to_string_lossy(),
        ],
    );
    assert!(qc.stdout.contains("quote-check:0094#k"));
    assert!(read_answer(&store(&root), "quote-check:0094#k").contains_key("qkeys") || qc.code == 0);
    let by_file = run(
        &root,
        &[
            "--answer",
            "record-format",
            "--result",
            "V",
            "--bundle",
            &bundle.join("MANIFEST.md").to_string_lossy(),
        ],
    );
    assert!(
        by_file.stdout.contains("record-format:0095"),
        "{}",
        by_file.stderr
    );
    let gone = run(
        &root,
        &[
            "--answer",
            "quote-check",
            "--result",
            "V",
            "--bundle",
            "/nonexistent/b",
        ],
    );
    assert_eq!(gone.code, 2);
    assert!(
        gone.stderr
            .contains("REFUSED - no bundle manifest at /nonexistent/b/MANIFEST.md"),
        "{}",
        gone.stderr
    );
}

// A modal check's answer names its kinds, a write-up check's its key.
// Asserts RECORD_CHECKS_OWED_BY_WORDS.answer_at_words_read.
#[test]
fn a_kind_or_a_key_answers_its_own_units() {
    let root = held("owed-answers-kind");
    edit_everything(&root);
    let kind = run(
        &root,
        &[
            "--answer",
            "modal-research",
            "--result",
            "A",
            "--kind",
            "sheet/well,x",
            "--reason",
            "the pop-up checked",
        ],
    );
    assert!(kind.stdout.contains("modal-accuracy:sheet/well"));
    let key = run(
        &root,
        &[
            "--answer",
            "source-applicability",
            "--result",
            "FITS",
            "--key",
            "key-a",
            "--reason",
            "the key checked",
        ],
    );
    assert!(key.stdout.contains("source-applicability:key-a"));
}

// A fix by another check's finding is a quote-check's alone, and on notes owed one.
#[test]
fn a_fix_by_another_check_is_a_quote_check_s_on_notes_owed_one() {
    // Asserts QUOTE_CHECK_SETTLED_BY_OTHER_FIX.hand_fix_declared.
    let root = held("owed-answers-fixed");
    edit_everything(&root);
    assert_eq!(
        run(
            &root,
            &[
                "--answer",
                "record-format",
                "--fixed-by",
                "x: y",
                "--result",
                "r"
            ]
        )
        .code,
        2
    );
    assert_eq!(
        run(
            &root,
            &[
                "--answer",
                "quote-check",
                "--fixed-by",
                "record-format: y",
                "--q",
                "94",
                "--notes",
                "nope"
            ]
        )
        .code,
        3
    );
}

// A fix by another check's finding is refused while the quotation's keys were never kept.
#[test]
fn a_fix_by_another_check_is_refused_while_no_quotation_key_was_kept() {
    // Asserts QUOTE_CHECK_SETTLED_BY_OTHER_FIX.hand_fix_declared.
    let root = held("owed-answers-fixed-refused");
    edit_everything(&root);
    let fixed = run(
        &root,
        &[
            "--answer",
            "quote-check",
            "--fixed-by",
            "source-reader: locator",
            "--q",
            "94",
            "--notes",
            "n",
        ],
    );
    assert_eq!(fixed.code, 2);
}

// A fix by another check's finding answers its quote-check once the quotation's keys were kept.
#[test]
fn a_fix_by_another_check_answers_once_the_quotation_s_keys_are_kept() {
    // Asserts QUOTE_CHECK_SETTLED_BY_OTHER_FIX.hand_fix_declared.
    let root = held("owed-answers-fixed-kept");
    edit_everything(&root);
    write_answer(&store(&root), "quote-check:0094#n", "old", "r", None).unwrap();
    let qk = super::super::answers::quotation_keys(&root, None, &["quote-check:0094#n".to_owned()])
        .unwrap();
    keep_reading(
        &store(&root),
        "quote-check:0094#n",
        &qk["quote-check:0094#n"],
        "qkeys",
    )
    .unwrap();
    let fixed = run(
        &root,
        &[
            "--answer",
            "quote-check",
            "--fixed-by",
            "source-reader: locator",
            "--q",
            "94",
            "--notes",
            "n",
        ],
    );
    assert!(fixed.code == 0 && fixed.stdout.contains("as another check's fix"));
}

// A declaration naming quote-check, alone or beside another check, or no check of the record, is refused by its name with nothing
// recorded, on a note whose quotation stands; a finding that only mentions quote-check after another check's name is taken.
#[test]
fn a_fix_of_quote_check_s_own_finding_is_refused() {
    // Asserts QUOTE_CHECK_SETTLED_BY_OTHER_FIX.hand_fix_declared.
    let root = held("owed-answers-fixed-own");
    edit_everything(&root);
    let slug = "quote-check:0094#n";
    write_answer(&store(&root), slug, "old", "r", None).unwrap();
    let qk = super::super::answers::quotation_keys(&root, None, &[slug.to_owned()]).unwrap();
    keep_reading(&store(&root), slug, &qk[slug], "qkeys").unwrap();
    let declare = |by: &str| {
        run(
            &root,
            &[
                "--answer",
                "quote-check",
                "--fixed-by",
                by,
                "--q",
                "94",
                "--notes",
                "n",
            ],
        )
    };
    for (by, why) in [
        ("quote-check: round 2, the date", "owes its confirming pass"),
        ("Quote-check round 2: the date", "owes its confirming pass"),
        ("record-format, quote-check: x", "owes its confirming pass"),
        ("the gloss: x", "one of intro-check, modal-depiction"),
        (": x", "one of intro-check, modal-depiction"),
    ] {
        let got = declare(by);
        assert!(got.code == 2 && got.stderr.contains(why), "{by}");
        assert!(got.stderr.contains("Q=0094 FOR=quote-check NOTES=n"));
        assert_eq!(read_answer(&store(&root), slug)["result"], "r");
    }
    assert_eq!(declare("record-format: a gloss quote-check read").code, 0);
}

// A note owed no quote-check answers none and refuses none, and a source-reader's answer on notes needs no bundle.
#[test]
fn a_fix_on_a_note_owed_nothing_answers_none() {
    // Asserts QUOTE_CHECK_SETTLED_BY_OTHER_FIX.hand_fix_declared.
    let root = held("owed-answers-fixed-none");
    edit_everything(&root);
    assert!(bundle_less_refusal("source-reader", "n", "").is_empty());
    let (done, refused) = fixed_answer(&root, "94", "zzz", "x").unwrap();
    assert!(done.is_empty() && refused.is_empty());
}

// The exit code of a declared hand fix of note `note` of question 0094.
fn declared(root: &std::path::Path, note: &str) -> i32 {
    let fixed = [
        "--answer",
        "quote-check",
        "--fixed-by",
        "source-reader: locator",
        "--q",
        "94",
        "--notes",
        note,
    ];
    run(root, &fixed).code
}

// A hand fix is refused where the note's link moved since its quotation was checked, though its source key stands.
#[test]
fn a_hand_fix_is_refused_once_the_note_s_link_moved() {
    // Asserts QUOTE_CHECK_SETTLED_BY_OTHER_FIX.hand_fix_declared.
    // Asserts QUOTE_CHECK_SETTLED_BY_OTHER_FIX.quotation_and_claim.
    let root = held("owed-answers-link-moved");
    edit_everything(&root);
    let (slug, at) = ("quote-check:0094#n".to_owned(), store(&root));
    let keys =
        super::super::answers::quotation_keys(&root, None, std::slice::from_ref(&slug)).unwrap();
    write_answer(&at, &slug, "old", "r", None).unwrap();
    keep_reading(&at, &slug, &keys[&slug], "qkeys").unwrap();
    let notes = std::fs::read_to_string(root.join(NOTES)).unwrap();
    put(
        &root,
        NOTES,
        &notes.replace("https://e.org/n", "https://e.org/elsewhere"),
    );
    assert_eq!(declared(&root, "n"), 2);
    put(&root, NOTES, &notes);
    assert_eq!(declared(&root, "n"), 0);
}

// A quotation key kept before the links were in it still counts, except where main's note links another page or the answer has
// since kept a key with its links.
#[test]
fn a_key_kept_without_its_links_is_still_read() {
    // Asserts QUOTE_CHECK_SETTLED_BY_OTHER_FIX.hand_fix_declared.
    // `n` is new since main; `k` links another page there.
    for (note, code) in [("n", 0), ("k", 2)] {
        let root = held("owed-answers-old-key");
        edit_everything(&root);
        let (slug, at) = (format!("quote-check:0094#{note}"), store(&root));
        let keys = super::super::answers::quotation_keys(&root, None, std::slice::from_ref(&slug))
            .unwrap();
        let old = keys[&slug].split_once('@').unwrap().0;
        write_answer(&at, &slug, "old", "r", None).unwrap();
        keep_reading(&at, &slug, old, "qkeys").unwrap();
        assert_eq!(declared(&root, note), code, "{note}");
    }
    let root = held("owed-answers-old-key-and-new");
    edit_everything(&root);
    let (slug, at) = ("quote-check:0094#n".to_owned(), store(&root));
    let keys =
        super::super::answers::quotation_keys(&root, None, std::slice::from_ref(&slug)).unwrap();
    let old = keys[&slug].split_once('@').unwrap().0;
    write_answer(&at, &slug, "old", "r", None).unwrap();
    for kept in [old.to_owned(), format!("{old}@another")] {
        keep_reading(&at, &slug, &kept, "qkeys").unwrap();
    }
    assert_eq!(declared(&root, "n"), 2);
}

// Whether the listing of the unanswered units names the quote-check of note `n`.
fn quote_owed(root: &std::path::Path) -> bool {
    run(root, &["--unanswered"])
        .stdout
        .contains("quote-check:0094#n ")
}

// The tree's notes with the link of note `n` moved to `page`.
fn link_to(root: &std::path::Path, notes: &str, page: &str) {
    let moved = notes.replace("https://e.org/n", &format!("https://e.org/{page}"));
    put(root, NOTES, &moved);
}

// A note new on the branch, quote-checked there, owes its quote-check again once its link opens a page no answer read, though no word
// of it changed; a link some answer read owes nothing, whichever answer that was.
#[test]
fn a_new_note_whose_link_moved_since_its_answer_owes_its_quote_check() {
    // Asserts RECORD_CHECKS_OWED_BY_WORDS.moved_link_owes.
    let root = held("owed-answers-new-note-link");
    edit_everything(&root);
    let notes = std::fs::read_to_string(root.join(NOTES)).unwrap();
    let checked = [
        "--answer",
        "quote-check",
        "--result",
        "0 findings",
        "--q",
        "94",
        "--reason",
        "read by hand here",
    ];
    assert!(quote_owed(&root));
    assert_eq!(run(&root, &checked).code, 0);
    assert!(!quote_owed(&root));
    link_to(&root, &notes, "elsewhere");
    let said = run(&root, &["--unanswered"]).stdout;
    assert!(said.contains("quote-check:0094#n "), "{said}");
    assert!(
        said.contains("link changed since it was answered"),
        "{said}"
    );
    assert_eq!(run(&root, &checked).code, 0);
    assert!(!quote_owed(&root));
    // the first page again: an earlier answer read it
    put(&root, NOTES, &notes);
    assert!(!quote_owed(&root));
    // the words changed and were read at the second page: the first was never read beside them
    let reworded = notes.replace("\"new\"", "\"newer\"");
    assert_ne!(reworded, notes);
    link_to(&root, &reworded, "elsewhere");
    assert!(quote_owed(&root));
    assert_eq!(run(&root, &checked).code, 0);
    assert!(!quote_owed(&root));
    put(&root, NOTES, &reworded);
    assert!(quote_owed(&root));
}

// The unit of note `n`'s quote-check, whether or not it is answered.
fn note_unit(root: &std::path::Path) -> Unit {
    let all = super::units(root, None, None, &super::super::FAMILIES, "").unwrap();
    all.into_iter()
        .find(|u| u.slug == "quote-check:0094#n")
        .unwrap()
}

// A bundle holding note `n` as it stands, and the answer recorded from it.
fn bundled(root: &std::path::Path) {
    let u = note_unit(root);
    let lines = format!(
        "unit: {} {}\nlink: {} {}\n",
        u.slug,
        u.fingerprint,
        u.slug,
        u.links.unwrap()
    );
    put(root, "bundle/MANIFEST.md", &lines);
}

fn recorded(root: &std::path::Path) -> i32 {
    let bundle = root.join("bundle").to_string_lossy().into_owned();
    let asked = [
        "--answer",
        "quote-check",
        "--result",
        "V",
        "--bundle",
        &bundle,
    ];
    run(root, &asked).code
}

// The link an answer keeps is the one its bundle held: a link moved by hand while the check ran is owed, and one the round's own EDITs
// moved before the round was recorded is not.
#[test]
fn an_answer_keeps_the_link_its_bundle_held_and_the_round_s_own_moves() {
    // Asserts RECORD_CHECKS_OWED_BY_WORDS.answer_at_words_read.
    // Asserts RECORD_CHECKS_OWED_BY_WORDS.own_edits_settle.
    for own in [false, true] {
        let root = held("owed-answers-bundle-link");
        edit_everything(&root);
        let notes = std::fs::read_to_string(root.join(NOTES)).unwrap();
        let slug = "quote-check:0094#n".to_owned();
        let read = || {
            let all = HashSet::from(["0094".to_owned()]);
            let rec = super::super::read_questions(&root, None, &all).unwrap();
            note_read(&rec, &slug)
        };
        bundled(&root);
        let before = read();
        link_to(&root, &notes, "elsewhere");
        if own {
            let said = settle_note(&store(&root), &slug, &before, &read()).unwrap();
            assert_eq!(said, "pending");
        }
        assert_eq!(recorded(&root), 0);
        assert_eq!(quote_owed(&root), !own, "{own}");
        assert!(!read_answer(&store(&root), &slug).contains_key("link_settles"));
        // the page the bundle held was read either way
        put(&root, NOTES, &notes);
        assert!(!quote_owed(&root), "{own}");
    }
}

// A record from before the pairs were kept is asked by its last answer's quotation key, and one that kept no link stands.
#[test]
fn an_older_answer_is_asked_by_the_links_it_kept() {
    // Asserts RECORD_CHECKS_OWED_BY_WORDS.moved_link_owes.
    let root = held("owed-answers-older-link");
    edit_everything(&root);
    let (u, at) = (note_unit(&root), store(&root));
    write_answer(&at, &u.slug, &u.fingerprint, "r", None).unwrap();
    assert!(stands(&at, &u));
    keep_reading(&at, &u.slug, "words", "qkeys").unwrap();
    assert!(stands(&at, &u));
    keep_reading(&at, &u.slug, "words@another", "qkeys").unwrap();
    assert!(!stands(&at, &u));
    let links = u.links.clone().unwrap();
    let half = links.split_once('@').unwrap().1;
    keep_reading(&at, &u.slug, &format!("words@{half}"), "qkeys").unwrap();
    assert!(stands(&at, &u));
    // links kept beside other words alone say nothing of these
    keep_reading(&at, &u.slug, "other@another", "links").unwrap();
    assert!(stands(&at, &u));
}
