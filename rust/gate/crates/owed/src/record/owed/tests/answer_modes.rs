// The answer modes of `record record-owed` on a scratch record, refused and recorded. Each test answers on a record of its own, since
// one record answering every mode in turn runs past the tenth of a second a test is held to.

use super::super::answers::{
    bundle_less_refusal, fixed_answer, keep_reading, read_answer, store, write_answer,
};
use super::run;
use crate::record::testkit::{edit_everything, held, put, NOTES};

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
        std::fs::read_dir(l7r_records::records::log_dir(&root, "bypass-log"))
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
        ("the gloss: x", "one of entry-drift, intro-check"),
        (": x", "one of entry-drift, intro-check"),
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
