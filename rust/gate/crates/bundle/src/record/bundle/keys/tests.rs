// Source bundles, the intro-check batch and the parts a question bundle borrows.

use std::path::Path;

use serde_json::json;

use super::*;
use crate::record::bundle::tests::{args, held as scratch, state};
use crate::record::testkit::edit_everything;
use crate::Reply;
use karo_gate_core::ci::fixtures::put;

fn bundle(root: &Path, extra: &[&str]) -> Reply {
    let r = root.to_string_lossy().into_owned();
    let mut a = vec!["--root", r.as_str()];
    a.extend(extra);
    crate::record::bundle::check::cli(&args(&a))
}

// The scratch record a source bundle is built on: `key-a`'s write-up and a citation note, committed as `origin/main`.
fn key_record(tag: &str) -> karo_os::tempdir::TempDir {
    let root = scratch(tag);
    put(
        &root,
        "research/sources/010-works-cited/00000/0001-key-a.html",
        "<p>Write-up A (https://e.org/a).</p>\n",
    );
    put(&root, "research/questions/citations/0001-key.notes.html", "<li data-note=\"key-a-2\">\u{300c}a quoted passage of twenty letters\u{300d} - and \u{300c}short\u{300d} (translated; original: \u{300c}an original long enough to keep\u{300d}) \u{300c}https://example.org/a/long/link\u{300d} <!-- \u{300c}a session note of some length\u{300d} --></li><li data-note=\"key-ab\">x</li>");
    let base = karo_gate_core::ci::fixtures::commit_all(&root, "a pointer");
    karo_gate_core::ci::fixtures::git(&root, &["update-ref", "refs/remotes/origin/main", &base]);
    root
}

// ...with every kind of edit since, `key-b`'s write-up, and a source-reader's earlier round returned and another running.
fn key_record_edited(tag: &str) -> karo_os::tempdir::TempDir {
    let root = key_record(tag);
    edit_everything(&root);
    put(
        &root,
        "research/sources/010-works-cited/00000/0002-key-b.html",
        "<p>B (https://e.org/b)</p>\n",
    );
    let reply = root.join("r.md");
    put(&root, "r.md", "clean\n");
    state(
        &root,
        &json!({"dispatches": {"a": {"check": "source-reader", "subjects": ["q:0094"], "t": 1.5, "state": "returned", "notes": ["n"], "reply": reply.to_string_lossy()}, "b": {"check": "source-reader", "subjects": ["q:0094"], "t": 2, "state": "running"}}}),
    );
    root
}

// A key's bundle refused, not owed or not there. The bundles of this file are spread over many tests, each on a scratch record of its
// own, because a test may take a tenth of a second at most and a few bundles together take longer.
#[test]
fn a_source_bundle_end_to_end() {
    let root = key_record("bundle-key");
    let o = root.join("out").to_string_lossy().into_owned();
    assert_eq!(bundle(&root, &["--key", "key-a", "--out", &o]).code, 3);
    assert_eq!(
        bundle(
            &root,
            &[
                "--key",
                "nope",
                "--not-owed-ok",
                "an audit asked",
                "--out",
                &o
            ]
        )
        .code,
        2
    );
}

// A key's bundle escaped, with the quotes its notes hold.
#[test]
fn a_source_bundle_escaped_holds_its_quotes() {
    let root = key_record("bundle-key-escaped");
    let o = root.join("out").to_string_lossy().into_owned();
    let r = bundle(
        &root,
        &[
            "--key",
            "key-a",
            "--not-owed-ok",
            "an audit asked",
            "--out",
            &o,
        ],
    );
    assert_eq!(r.code, 0);
    let quoted: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(root.join("out/quotes.json")).unwrap())
            .unwrap();
    assert_eq!(
        quoted,
        json!([
            "a quoted passage of twenty letters",
            "an original long enough to keep"
        ])
    );
    assert!(root.join("out/tags.md").is_file());
}

// A key's whole bundle for a question: the claims to read, what changed since the last round, the images given.
#[test]
fn a_source_bundle_whole_for_a_question() {
    let root = key_record_edited("bundle-key-whole");
    let o = root.join("out").to_string_lossy().into_owned();
    let whole = bundle(
        &root,
        &[
            "--key",
            "key-b",
            "--whole",
            "--question",
            "0094",
            "--out",
            &format!("{o}/w"),
            "--images",
            &format!("{}/r.md", root.display()),
        ],
    );
    assert_eq!(whole.code, 0);
    assert!(whole
        .stdout
        .starts_with("sources-consulted: earlier reads\n"));
    let text = std::fs::read_to_string(root.join("out/w/MANIFEST.md")).unwrap();
    assert!(
        text.contains("## The claims to read")
            && text.contains("```diff\n--- at the last round\n+++ now\n")
            && text.contains("- `images/key-b-r.md`")
    );
    // source-reader judges no tag
    assert!(!root.join("out/w/tags.md").exists());
}

// A source-pages helper that fails has its words warned and fails the bundle with its code, one key's or several's, and none is left: an
// agent handed it would look for a page that was never saved. Below, a key whose write-up has no pointer still bundles.
#[test]
fn a_source_bundle_whose_helper_fails() {
    let root = key_record_edited("bundle-key-fails");
    let o = root.join("out").to_string_lossy().into_owned();
    put(
        &root,
        "stub-answer.json",
        r#"{"code": 2, "text": "pointer | file | state\nno"}"#,
    );
    let failed = bundle(
        &root,
        &[
            "--key",
            "key-b",
            "--whole",
            "--new",
            "a claim read",
            "--out",
            &format!("{o}/f"),
        ],
    );
    assert!(failed.stderr.contains("pointer | file | state"));
    assert!(failed.stderr.contains("key-b's page was not saved"));
    assert_eq!(failed.code, 2);
    assert!(!root.join("out/f").exists());
    let several = [
        "--keys",
        "key-b",
        "--not-owed-ok",
        "a batch asked",
        "--out",
        &format!("{o}/s"),
    ];
    assert_eq!(bundle(&root, &several).code, 2);
    assert!(!root.join("out/s").exists());
}

// A page already judged for the question is read again on a reason, which the bundle's own command takes and hands on.
#[test]
fn a_source_bundle_hands_on_its_reason_to_read_again() {
    let root = key_record_edited("bundle-key-reread");
    let out = root.join("out").to_string_lossy().into_owned();
    put(
        &root,
        "stub-answer.json",
        r#"{"code": 2, "unless": "the page was rewritten", "text": "already read"}"#,
    );
    let ask = [
        "--key",
        "key-b",
        "--whole",
        "--question",
        "0094",
        "--out",
        &out,
    ];
    assert_eq!(bundle(&root, &ask).code, 2);
    let again = [&ask[..], &["--reread", "the page was rewritten"]].concat();
    assert_eq!(bundle(&root, &again).code, 0);
}

#[test]
fn a_source_bundle_whose_key_has_no_pointer() {
    let root = key_record_edited("bundle-key-nopointer");
    let o = root.join("out").to_string_lossy().into_owned();
    put(
        &root,
        "research/sources/010-works-cited/00000/0003-key-n.html",
        "<p>no pointer</p>\n",
    );
    assert_eq!(
        bundle(
            &root,
            &[
                "--key",
                "key-n",
                "--not-owed-ok",
                "an audit asked",
                "--out",
                &format!("{o}/n")
            ]
        )
        .code,
        0
    );
}

#[test]
fn several_keys_and_the_intro_batch() {
    let root = scratch("bundle-keys");
    put(
        &root,
        "research/sources/040-uncited-works/20501-key-c.html",
        "<p>C (https://e.org/c)</p>\n",
    );
    let o = root.join("out").to_string_lossy().into_owned();
    assert_eq!(
        bundle(&root, &["--keys", "key-a key-c", "--out", &o]).code,
        3
    );
    assert_eq!(
        bundle(&root, &["--keys", "nope key-a", "--out", &o]).code,
        2
    );
    let r = bundle(
        &root,
        &[
            "--keys",
            "key-a key-c",
            "--not-owed-ok",
            "a batch asked",
            "--out",
            &o,
        ],
    );
    assert_eq!(r.code, 0);
    assert!(root.join("out/pages/key-c.quotes.json").is_file());
    // the source tags, which the agent's file does not hold, are in the bundle once whatever the keys
    let text = std::fs::read_to_string(root.join("out/MANIFEST.md")).unwrap();
    assert_eq!(
        text.matches("## `tags.md` - origin `research/source-tags.md`")
            .count(),
        1
    );
    assert!(text.contains("- `kind=primary` - **Primary**"));
    assert!(bundle(&root, &["--keys", " "])
        .stderr
        .contains("IndexError"));
}

// The intro-check batch of several questions.
#[test]
fn the_intro_batch() {
    let root = scratch("bundle-intro");
    let o = root.join("out").to_string_lossy().into_owned();
    let intro = bundle(
        &root,
        &[
            "--for",
            "intro-check",
            "--qs",
            "0094 0095",
            "--not-owed-ok",
            "a backfill asked",
            "--out",
            &format!("{o}/i"),
        ],
    );
    assert_eq!(intro.code, 0);
    assert!(root.join("out/i/q-0095.txt").is_file());
}

#[test]
fn an_intro_check_not_owed_or_of_no_question_is_refused() {
    let root = scratch("bundle-intro-refused");
    let o = root.join("out").to_string_lossy().into_owned();
    assert_eq!(
        bundle(&root, &["0094", "--for", "intro-check", "--out", &o]).code,
        3
    );
    assert_eq!(
        bundle(
            &root,
            &[
                "--for",
                "intro-check",
                "--qs",
                "0777",
                "--not-owed-ok",
                "a backfill asked"
            ]
        )
        .code,
        2
    );
    assert!(bundle(&root, &["--for", "intro-check"])
        .stderr
        .contains("IndexError"));
}

// One question's intro-check, owed once its intro is edited.
#[test]
fn an_edited_intro_is_owed_its_check() {
    let root = scratch("bundle-intro-one");
    let o = root.join("out").to_string_lossy().into_owned();
    edit_everything(&root);
    let one = bundle(
        &root,
        &["0094", "--for", "intro-check", "--out", &format!("{o}/one")],
    );
    assert_eq!(one.code, 0);
}

#[test]
fn the_borrowed_parts_and_their_failures() {
    let root = scratch("bundle-keys-parts");
    let out = root.join("o");
    std::fs::create_dir_all(&out).unwrap();
    assert_eq!(residue_pages(&out).unwrap(), 0);
    put(&root, "o/quote-verbatim.json", &json!({"footnotes": [{"links": ["https://a"], "passages": [{"quotation": "VERBATIM"}]}, {"links": ["https://b"]}]}).to_string());
    assert_eq!(residue_pages(&out).unwrap(), 0);
    put(&root, "o/quote-verbatim.json", "not json");
    assert!(residue_pages(&out).is_err());
    assert!(scoped_verbatim(&out, "").is_err());
    put(&root, "o/quote-verbatim.json", "{}");
    assert!(scoped_verbatim(&out, "").unwrap_err().contains("KeyError"));
    put(&root, "o/quote-verbatim.json", "[]");
    assert!(scoped_verbatim(&out, "").is_err());
    put(&root, "o/quote-verbatim.json", &json!({"footnotes": [{"id": 1, "key": "", "class": "c", "passages": [{"quote": "the kept text"}, {"original": null}]}, {"id": 2, "assertion": "said here"}]}).to_string());
    put(
        &root,
        "o/page.html",
        "<p>the kept text and <b>said</b> here</p>",
    );
    let text = scoped_verbatim(&out, "head\n").unwrap();
    assert!(text.contains("  1 c - None\n  2 None - None\n  (scoped to the 2 footnote(s)"));
    std::fs::write(out.join("page.html"), [0xff]).unwrap();
    assert!(scoped_verbatim(&out, "").is_err());
    assert!(scoped_verbatim(&root.join("none"), "").is_err());
    assert!(images_section(
        &out,
        &[root.join("none").to_string_lossy().into_owned()],
        None
    )
    .unwrap()
    .is_empty());
    put(&root, "imgs/a.png", "a");
    let dir = root.join("imgs").to_string_lossy().into_owned();
    std::fs::write(out.join("images"), "a file in the way").unwrap();
    assert!(images_section(&out, std::slice::from_ref(&dir), None).is_err());
    assert_eq!(
        ledger_part("before\npointer | file | state\nrows"),
        "before"
    );
    assert_eq!(ledger_part("only"), "only");
    put(
        &root,
        "research/questions/citations/0001-x.notes.html",
        "<li data-note=\"key-a\">x</li>",
    );
    std::fs::write(root.join("research/questions/0099-bad.notes.html"), [0xff]).unwrap();
    assert!(quoted_passages(&root, "key-a").is_err());
}

#[test]
fn what_changed_since_a_source_readers_last_round() {
    let root = scratch("bundle-keys-since");
    edit_everything(&root);
    put(
        &root,
        "research/questions/0094-trade.drawing.notes.html",
        "<li data-note=\"d\">\"drawn\" <a href=\"x\"><code>key-b</code></a></li>",
    );
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs_f64();
    state(
        &root,
        &json!({"dispatches": {"a": {"check": "source-reader", "subjects": ["q:0094"], "t": now, "state": "returned"}}}),
    );
    let unit = |slug: &str| karo_maps_record::units::Unit {
        slug: slug.to_owned(),
        occasion: String::new(),
        fingerprint: String::new(),
        reading: String::new(),
        links: None,
    };
    let text = since_last_round(
        &root,
        &[
            unit("source-reader:0094#n"),
            unit("source-reader:0094.drawing#d"),
            unit("source-reader:0095#x"),
            unit("quote-check:0094#k"),
        ],
    )
    .unwrap();
    assert!(text.contains("### `research/questions/0094-trade.notes.html` | n"));
    let claims = claims_read(
        &root,
        &[
            unit("source-reader:0094#n"),
            unit("source-reader:0094.drawing#d"),
        ],
    )
    .unwrap();
    assert!(claims.contains("0094-trade.drawing.notes.html"));
    assert_eq!(
        since_last_round(&root, &[unit("source-reader:0095#x")]).unwrap(),
        ""
    );
    // a round older than every commit (an epoch git reads as one: past 10^8) reads the note's words at that round as empty, so the
    // whole note is new
    state(
        &root,
        &json!({"dispatches": {"a": {"check": "source-reader", "subjects": ["q:0094"], "t": 1_000_000_000.0, "state": "returned"}}}),
    );
    let text = since_last_round(&root, &[unit("source-reader:0094#k")]).unwrap();
    let whole = text.contains("### `research/questions/0094-trade.notes.html` | k");
    assert!(whole, "{text}");
}

// A bundle with no out directory is named for its keys or its questions.
#[test]
fn a_bundle_with_no_out_directory_is_named_for_its_keys_or_questions() {
    let root = scratch("bundle-keys-named");
    let r = root.to_string_lossy().into_owned();
    let default = crate::record::bundle::check::cli(&crate::record::bundle::tests::args(&[
        "--root",
        &r,
        "--keys",
        "key-a",
        "--not-owed-ok",
        "a batch asked",
    ]));
    assert!(default.stdout.contains("keys-key-a-1"));
    let intro = crate::record::bundle::check::cli(&crate::record::bundle::tests::args(&[
        "--root",
        &r,
        "--for",
        "intro-check",
        "--qs",
        "0094 0095",
        "--not-owed-ok",
        "a backfill asked",
    ]));
    assert!(intro.stdout.contains("intro-0094-2"));
    let one = crate::record::bundle::check::cli(&crate::record::bundle::tests::args(&[
        "--root",
        &r,
        "--for",
        "intro-check",
        "--qs",
        "0095",
        "--not-owed-ok",
        "a backfill asked",
    ]));
    assert!(one.stdout.contains("intro-0095 "));
}

// Two sources' page images of one file name are each named by their source key: `<key>=<file|dir>` names its key, a source bundle's own
// key names an entry without one, and two unkeyed images of one name are refused with the fix, never one copied over the other.
#[test]
fn page_images_are_named_by_their_source() {
    let root = scratch("bundle-keys-images-by-source");
    let out = root.join("out");
    put(&root, "liu/img/pdf-p2-02.png", "liu");
    put(&root, "nish/img/pdf-p2-02.png", "nish");
    put(&root, "nish/img/nish-p3.png", "three");
    let liu = root.join("liu/img").to_string_lossy().into_owned();
    let nish = root.join("nish/img").to_string_lossy().into_owned();
    let both = [format!("liu-jin={liu}"), format!("nishikawa-1994={nish}")];
    let text = images_section(&out, &both, None).unwrap();
    assert!(text.contains("- `images/liu-jin-pdf-p2-02.png`\n"));
    assert!(text.contains("- `images/nishikawa-1994-pdf-p2-02.png`\n"));
    let read = |n: &str| std::fs::read_to_string(out.join("images").join(n)).unwrap();
    assert_eq!(read("liu-jin-pdf-p2-02.png"), "liu");
    assert_eq!(read("nishikawa-1994-pdf-p2-02.png"), "nish");
    let own = images_section(&root.join("o2"), std::slice::from_ref(&nish), Some("nish")).unwrap();
    assert!(own.contains("- `images/nish-p3.png`\n- `images/nish-pdf-p2-02.png`\n"));
    let clash = images_section(&root.join("o3"), &[liu, nish], None).unwrap_err();
    assert!(clash.contains("would both be images/pdf-p2-02.png"));
    assert!(clash.contains("IMAGES=\"<key>=<file|dir> ...\""));
    assert!(!root.join("o3/images").exists());
}
