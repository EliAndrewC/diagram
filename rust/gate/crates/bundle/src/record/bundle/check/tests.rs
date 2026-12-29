// Question bundles, notes and the parts a bundle cuts, on the testkit's record, the helpers answered by the stand-in below.

use std::collections::HashSet;
use std::path::Path;

use serde_json::json;

use super::*;
use crate::record::bundle::tests::{args, held as scratch, state};
use crate::record::testkit::edit_everything;
use karo_gate_core::ci::fixtures::put;

// The stand-in for the helpers: a fixed answer for each, or the one a test writes to `stub-answer.json`.
pub(crate) fn stub_run(name: &str, args: &[String], root: &Path) -> Result<(i32, String), String> {
    // a test's own answer, for every helper or for the one it names
    if let Ok(said) = std::fs::read_to_string(root.join("stub-answer.json")) {
        let said: serde_json::Value = serde_json::from_str(&said).unwrap();
        if let Some(e) = said["error"].as_str() {
            return Err(e.to_owned());
        }
        let only = said["only"].as_str().is_none_or(|o| o == name)
            && !args.iter().any(|a| said["unless"] == a.as_str());
        let code = i32::try_from(said["code"].as_i64().unwrap_or(0)).unwrap_or(0);
        return Ok((
            if only { code } else { 0 },
            said["text"].as_str().unwrap_or("").to_owned(),
        ));
    }
    let mut text = format!("{name} ran {}\n", args.join(" "));
    if name == "quote_verbatim" {
        // the bundle always names the report's file
        let at = args.iter().position(|a| a == "--json").unwrap();
        let data = std::fs::read_to_string(root.join("qv.json"))
            .unwrap_or_else(|_| "{\"footnotes\": []}".to_owned());
        std::fs::write(&args[at + 1], data).unwrap();
        "quote-verbatim:\n  fn-1 key - OK\nkept line\n".clone_into(&mut text);
    }
    if name == "source_pages" {
        std::fs::create_dir_all(&args[0]).unwrap();
        std::fs::write(Path::new(&args[0]).join("MANIFEST.txt"), "m\n").unwrap();
        let ledger = if args.iter().any(|a| a == "--question") {
            "sources-consulted: earlier reads\n"
        } else {
            ""
        };
        text = format!("{ledger}pointer | file | state\nx | y | FETCHED\n");
    }
    Ok((0, text))
}

#[test]
fn the_helpers_themselves_run_when_the_stub_is_off() {
    let root = scratch("bundle-check-real");
    super::STUBBED.with(|s| s.set(false));
    let (code, text) = run_script(
        "style_prepass",
        &args(&["9999", "--root", &root.to_string_lossy()]),
        &root,
    )
    .unwrap();
    assert_eq!(code, 2);
    assert!(text.contains("no question is '9999'"));
    assert!(run_script("nope", &[], &root)
        .unwrap_err()
        .contains("no helper nope"));
    super::STUBBED.with(|s| s.set(true));
}

fn keys(list: &[&str]) -> HashSet<String> {
    list.iter().map(|s| (*s).to_owned()).collect()
}

fn bundle(root: &Path, extra: &[&str]) -> Reply {
    let r = root.to_string_lossy().into_owned();
    let mut a = vec!["--root", r.as_str()];
    a.extend(extra);
    cli(&args(&a))
}

#[test]
fn the_pure_parts_of_a_bundle() {
    assert_eq!(cited_keys("<a href=\"x\"> <code>k-1</code> </a><a href=\"y\"><code>k-1</code></a><a href=\"z\"><code>k2</code></a>"), vec!["k-1", "k2"]);
    assert_eq!(
        url_of("<p>(https://e.org/Edo_(x)), 5 August;</p>"),
        "https://e.org/Edo_(x)"
    );
    assert_eq!(
        url_of("see https://e.org/a?b=1&amp;c=2."),
        "https://e.org/a?b=1&c=2"
    );
    assert_eq!(url_of("none"), "");
    let html = "<h2 id=\"t\">T</h2>\n<p>one<sup data-note=\"a\"></sup></p>\n<ul><li>lead<ul><li>inner<sup data-note=\"b\"></sup></li></ul> tail<sup data-note=\"c\"></sup></li></ul>\n<li>open<ul>\n<p>bare\n<p>bare";
    let cut = excerpt(html, &keys(&["c"]), false);
    assert!(cut.starts_with("<h2 id=\"t\">T</h2>\n<!-- an EXCERPT: only the blocks carrying the named notes -->\n<li>lead"));
    assert!(!excerpt(html, &keys(&["b"]), false).contains("<li>lead"));
    let bare = excerpt(html, &keys(&["a"]), true);
    assert!(bare.contains("and every block carrying none") && bare.contains("<p>bare\n"));
    assert!(excerpt("<p>x</p>", &keys(&["a"]), false).starts_with("<!-- an EXCERPT"));
    let notes = "<li data-note=\"a\">A</li>\n<li data-note=\"b\">B</li>\n";
    assert_eq!(
        notes_subset(notes, &keys(&["b"])),
        "<li data-note=\"b\">B</li>\n"
    );
    assert_eq!(parts("bogus"), parts("all"));
    assert_eq!(flat(" a \n b "), "a b");
    assert_eq!(untagged("<b>x</b>"), "x");
    assert_eq!(
        report_lines("head\n  fn-1 k - OK\ntail"),
        vec!["head", "tail"]
    );
    assert_eq!(dumps(&json!({"a": [1]})), "{\n \"a\": [\n  1\n ]\n}\n");
    assert_eq!(out_or("", "x".to_owned()), default_root().join("x"));
    assert_eq!(out_or("./o/", "x".to_owned()), Path::new("o"));
}

#[test]
fn a_registry_entry_and_a_fresh_directory() {
    let root = scratch("bundle-check-files");
    put(
        &root,
        "research/sources/040-uncited-works/0002-fires-in-key-a.html",
        "x",
    );
    assert_eq!(
        registry_entry(&root, "key-a"),
        Some(root.join("research/sources/010-works-cited/00000/0001-key-a.html"))
    );
    assert_eq!(registry_entry(&root, "none"), None);
    let out = root.join("o");
    fresh(&out).unwrap();
    put(&root, "o/MANIFEST.md", "m");
    fresh(&out).unwrap();
    assert!(!out.join("MANIFEST.md").exists());
    put(&root, "o/x", "x");
    assert!(fresh(&out)
        .unwrap_err()
        .contains("exists and is not a bundle"));
    assert!(fresh(&root.join("research/STYLE.md")).is_err());
    assert!(inline(
        &root,
        &[("research".to_owned(), String::new(), String::new())]
    )
    .unwrap()
    .is_empty());
    std::fs::write(root.join("bad.txt"), [0xff]).unwrap();
    assert!(inline(
        &root,
        &[("bad.txt".to_owned(), String::new(), String::new())]
    )
    .is_err());
    assert!(manifest(
        &root,
        &root,
        "t",
        &[("bad.txt".to_owned(), String::new(), String::new())]
    )
    .is_err());
}

// A question's bundle and its quote-check bundles. The bundles of this file are spread over many tests, each on a scratch record of its
// own, because a test may take a tenth of a second at most and a few bundles together take longer.
#[test]
fn a_question_bundle_end_to_end() {
    let root = scratch("bundle-check-q");
    edit_everything(&root);
    let out = root.join("out");
    let o = out.to_string_lossy().into_owned();
    let all = bundle(&root, &["0094", "--out", &format!("{o}/a"), "--no-quotes"]);
    assert_eq!(all.code, 0);
    let text = std::fs::read_to_string(out.join("a/MANIFEST.md")).unwrap();
    assert!(text.contains("| `prepass.txt` | `make record-prepass Q=0094` |"));
    assert!(
        text.contains("## The change (feature 375, FR-006)")
            && text.contains("changed-note: research/questions/0094-trade.notes.html | ")
    );
    assert!(
        text.contains("| `sources/key-a.html` |")
            && text.contains("changed-block: research/questions/0094-trade.html | ")
    );
    put(&root, "qv.json", &qv());
    let q = bundle(
        &root,
        &["0094", "--for", "quote-check", "--out", &format!("{o}/b")],
    );
    assert_eq!(q.code, 0);
    let text = std::fs::read_to_string(out.join("b/MANIFEST.md")).unwrap();
    assert!(
        text.contains("| `pages/` | `the host's page cache (feature 288)` |")
            && out.join("b/pages/MANIFEST.txt").is_file()
    );
}

// The quote-verbatim report the stub's helper writes: two footnotes, one an absence.
fn qv() -> String {
    json!({"footnotes": [{"id": "fn-1", "key": "key-a", "readability": "OK", "links": ["https://e.org/b", "ftp://x", "https://e.org/b"], "passages": [{"quote": "a passage", "quotation": "NOT FOUND"}], "assertion": ""}, {"id": "fn-2", "class": "absence", "links": ["https://e.org/c"], "passages": [{"quote": "", "original": "x", "quotation": "VERBATIM"}], "assertion": "A short distance apart."}]}).to_string()
}

// A quote-check bundle scoped to the notes asked.
#[test]
fn a_quote_check_bundle_scoped_to_its_notes() {
    let root = scratch("bundle-check-q-scoped");
    edit_everything(&root);
    let out = root.join("out");
    let o = out.to_string_lossy().into_owned();
    put(&root, "qv.json", &qv());
    let scoped = bundle(
        &root,
        &[
            "0094",
            "--for",
            "quote-check",
            "--notes",
            "k,",
            "--out",
            &format!("{o}/c"),
        ],
    );
    assert_eq!(scoped.code, 0);
    let report = std::fs::read_to_string(out.join("c/quote-verbatim.txt")).unwrap();
    assert!(
        report.contains("(scoped to the 2 footnote(s)") && report.contains("  fn-2 absence - None")
    );
}

// The bundles of the record-style and translation checks, each with the file its check reads.
#[test]
fn a_question_bundle_for_each_style_check() {
    let root = scratch("bundle-check-q-style");
    edit_everything(&root);
    style_bundles(
        &root,
        &[
            ("record-style", "style-prepass.txt"),
            ("translation-check", "translations.txt"),
        ],
    );
}

#[test]
fn a_question_bundle_for_the_format_check() {
    let root = scratch("bundle-check-q-format");
    edit_everything(&root);
    style_bundles(&root, &[("record-format", "glossary-variants.txt")]);
}

// Each check's bundle of question 0094 escaped, with the style guide given as an extra file: each holds the file named with it.
fn style_bundles(root: &Path, checks: &[(&str, &str)]) {
    let out = root.join("out");
    let o = out.to_string_lossy().into_owned();
    for (for_, file) in checks {
        let r = bundle(
            root,
            &[
                "0094",
                "--for",
                for_,
                "--not-owed-ok",
                "an audit asked",
                "--out",
                &format!("{o}/{for_}"),
                "--extra",
                "research/STYLE.md",
                &format!("{}/research/STYLE.md", root.display()),
            ],
        );
        assert_eq!(r.code, 0);
        assert!(out.join(for_).join(file).is_file());
    }
}

// A bundle carries the images it is given.
#[test]
fn a_question_bundle_with_images() {
    let root = scratch("bundle-check-q-kind");
    edit_everything(&root);
    let out = root.join("out");
    let o = out.to_string_lossy().into_owned();
    let images = root.join("imgs");
    put(&root, "imgs/p1.png", "one");
    let _im = bundle(
        &root,
        &[
            "0094",
            "--no-quotes",
            "--out",
            &format!("{o}/im"),
            "--images",
            &images.to_string_lossy(),
            "/no/such.png",
        ],
    );
    assert!(std::fs::read_to_string(out.join("im/MANIFEST.md"))
        .unwrap()
        .contains("- `images/p1.png`"));
}

#[test]
fn the_refusals_of_a_question_bundle() {
    let root = scratch("bundle-check-refused");
    let o = root.join("out").to_string_lossy().into_owned();
    assert!(bundle(&root, &["0094", "--out", &o])
        .stderr
        .starts_with("check-bundle: REFUSED - no record check is owed"));
    assert_eq!(bundle(&root, &["0777"]).code, 2);
    assert_eq!(bundle(&root, &[]).code, 2);
    assert_eq!(bundle(&root, &["--for", "bogus", "0094"]).code, 2);
    assert_eq!(bundle(&root, &["--bogus"]).code, 2);
}

// An out directory that is not a bundle is refused, and the notes are printed.
#[test]
fn a_busy_out_directory_is_refused_and_the_notes_are_printed() {
    let root = scratch("bundle-check-busy");
    let o = root.join("out").to_string_lossy().into_owned();
    put(&root, "out/x", "x");
    let busy = bundle(
        &root,
        &[
            "0094",
            "--not-owed-ok",
            "an audit asked",
            "--no-quotes",
            "--out",
            &o,
        ],
    );
    assert_eq!(busy.code, 1);
    assert!(busy.stderr.contains("exists and is not a bundle"));
    let printed = bundle(&root, &["0094", "--notes", "k", "--print-notes"]);
    assert!(printed
        .stdout
        .contains("== research/questions/0094-trade.notes.html\n<li data-note=\"k\">"));
    assert_eq!(bundle(&root, &["0094", "--print-notes"]).code, 2);
    assert_eq!(
        bundle(&root, &["0777", "--notes", "k", "--print-notes"]).code,
        2
    );
}

// A helper that says no fails the bundle with its words.
#[test]
fn a_helper_that_fails_fails_the_bundle() {
    let root = scratch("bundle-check-helpers");
    let o = root.join("out").to_string_lossy().into_owned();
    put(
        &root,
        "stub-answer.json",
        r#"{"code": 5, "text": "helper said no"}"#,
    );
    for for_ in ["record-format", "record-style", "quote-check"] {
        let r = bundle(
            &root,
            &[
                "0094",
                "--for",
                for_,
                "--not-owed-ok",
                "an audit asked",
                "--out",
                &format!("{o}2/{for_}"),
            ],
        );
        assert_eq!(r.code, 5);
        assert!(r.stderr.contains("helper said no"));
    }
}

// A helper that dies fails the bundle, and a note quoting no original owes no translated pair.
#[test]
fn a_helper_that_dies_fails_the_bundle_and_a_note_with_no_original_owes_no_pair() {
    let root = scratch("bundle-check-helpers-die");
    let o = root.join("out").to_string_lossy().into_owned();
    put(
        &root,
        "stub-answer.json",
        r#"{"error": "Traceback (most recent call last):\nOSError: no"}"#,
    );
    assert_eq!(
        bundle(
            &root,
            &[
                "0094",
                "--for",
                "record-format",
                "--not-owed-ok",
                "an audit asked",
                "--out",
                &format!("{o}3")
            ]
        )
        .code,
        1
    );
    put(
        &root,
        "research/questions/0094-trade.notes.html",
        "<li data-note=\"q\">\"x\"</li>",
    );
    // a note quoting no original owes no pair, and the bundle is built
    assert_eq!(
        bundle(
            &root,
            &[
                "0094",
                "--for",
                "translation-check",
                "--not-owed-ok",
                "an audit asked",
                "--out",
                &format!("{o}4")
            ]
        )
        .code,
        0
    );
}

#[test]
fn a_large_question_is_batched() {
    let root = scratch("bundle-check-batches");
    let note = |k: usize| format!("<li data-note=\"n{k}\">\"{}\"</li>\n", "w".repeat(5000));
    let notes: String = (0..5).map(note).collect::<Vec<_>>().concat();
    put(
        &root,
        "research/questions/0094-trade.notes.html",
        &format!("<ol>\n{notes}</ol>\n"),
    );
    put(
        &root,
        "research/questions/0094-trade.html",
        "<h2 id=\"t\">Trade</h2>\n<p>A claim.<sup data-note=\"n4\"></sup></p>\n<p>bare</p>\n",
    );
    let base = karo_gate_core::ci::fixtures::commit_all(&root, "big notes");
    karo_gate_core::ci::fixtures::git(&root, &["update-ref", "refs/remotes/origin/main", &base]);
    put(&root, "research/questions/0094-trade.html", "<h2 id=\"t\">Trade</h2>\n<p>A claim.<sup data-note=\"n4\"></sup></p>\n<p>bare, changed</p>\n");
    let o = root.join("out").to_string_lossy().into_owned();
    put(&root, "out/MANIFEST.md", "stale");
    let r = bundle(&root, &["0094", "--for", "quote-check", "--out", &o]);
    assert_eq!(r.code, 0);
    assert!(
        r.stdout
            .contains("over 12,000 bytes - 3 quote-check bundles")
            && r.stdout.contains("batch-1/MANIFEST.md")
            && !r.stdout.contains("batch-3/MANIFEST.md")
    );
    // catches batches named with no word that their agents go together
    assert!(r
        .stdout
        .contains("one agent each, all in one message, 4 or more as one check-wave workflow"));
    assert!(!root.join("out/MANIFEST.md").exists());
    std::fs::write(
        root.join("research/questions/0094-trade.notes.html"),
        [0xff],
    )
    .unwrap();
    assert!(note_batches(&root, "0094", &HashSet::new()).is_err());
    assert!(changed_section(
        &root,
        &["research/questions/0094-trade.notes.html".to_owned()]
    )
    .is_err());
    assert!(print_notes(&mut Run::new(&root), &root, "0094", &keys(&["x"])).is_err());
}

#[test]
fn earlier_rounds_ride_a_bundle() {
    let root = scratch("bundle-check-earlier");
    edit_everything(&root);
    let reply = root.join("reply.md");
    put(
        &root,
        "reply.md",
        "1. a finding of some length, unrecorded here\n",
    );
    state(
        &root,
        &json!({"dispatches": {"a": {"check": "record-format", "subjects": ["q:0094"], "t": 1, "state": "returned", "reply": reply.to_string_lossy()}}}),
    );
    let o = root.join("out").to_string_lossy().into_owned();
    let r = bundle(&root, &["0094", "--for", "record-format", "--out", &o]);
    assert_eq!(r.code, 0);
    assert!(std::fs::read_to_string(root.join("out/MANIFEST.md"))
        .unwrap()
        .contains("## Earlier rounds (feature 393)"));
    // its last round kept no snapshot, so the scope is said under the title
    let top = std::fs::read_to_string(root.join("out/MANIFEST.md")).unwrap();
    assert!(top.lines().nth(2).unwrap_or("").starts_with("**Scope: the whole unit (451 T249).** No snapshot was kept of what the last round of record-format on q:0094 was bundled"), "{top}");
}

#[test]
fn the_rare_paths_of_a_question_bundle() {
    let root = scratch("bundle-check-rare");
    assert!(
        changed_section(&root, &["research/questions/0777-none.html".to_owned()])
            .unwrap()
            .contains("(none - every block and note predates this change")
    );
    let bare = crate::checks::scratch("bundle-check-nocommit");
    karo_gate_core::ci::fixtures::held(&bare, &["-b", "main"]);
    assert!(changed_section(&bare, &["x.notes.html".to_owned()])
        .unwrap()
        .contains("(none - "));
    notes_citing_key_a(&root);
    let o = root.join("out").to_string_lossy().into_owned();
    let r = bundle(
        &root,
        &[
            "0094",
            "--notes",
            "k",
            "--not-owed-ok",
            "an audit asked",
            "--no-quotes",
            "--out",
            &o,
        ],
    );
    assert_eq!(r.code, 0);
}

// Question 0094's notes and its drawing's, each citing `key-a`, one note twice.
fn notes_citing_key_a(root: &Path) {
    put(
        root,
        "research/questions/0094-trade.drawing.notes.html",
        "<li data-note=\"k\"><a href=\"x\"><code>key-a</code></a></li>",
    );
    put(root, "research/questions/0094-trade.notes.html", "<li data-note=\"k\"><a href=\"x\"><code>key-a</code></a> again <a href=\"y\"><code>key-a</code></a></li><li data-note=\"j\"><a href=\"z\"><code>key-a</code></a></li>");
}

// Owed notes over the budget are split as a whole question's are, notes named by hand too; without it one agent is handed them all. Once
// the split leaves nothing but its batches, the same OUT still takes the next bundle.
#[test]
fn owed_notes_over_the_budget_are_batched() {
    let root = scratch("bundle-check-owed-batches");
    let page = |word: &str| {
        let notes: String = (0..4)
            .map(|k| format!("<li data-note=\"n{k}\">\"{}\"</li>\n", word.repeat(5000)))
            .collect();
        format!("<ol>\n{notes}<li data-note=\"same\">x</li></ol>\n")
    };
    let notes = "research/questions/0094-trade.notes.html";
    put(&root, notes, &page("w"));
    let base = karo_gate_core::ci::fixtures::commit_all(&root, "big notes");
    karo_gate_core::ci::fixtures::git(&root, &["update-ref", "refs/remotes/origin/main", &base]);
    put(&root, notes, &page("v"));
    let o = root.join("out").to_string_lossy().into_owned();
    let r = bundle(&root, &["0094", "--for", "quote-check", "--out", &o]);
    assert_eq!(r.code, 0, "{}", r.stderr);
    assert!(r.stdout.contains("2 quote-check bundles"), "{}", r.stdout);
    let first = std::fs::read_to_string(root.join("out/batch-1/MANIFEST.md")).unwrap();
    assert!(first.contains("#n0 ") && first.contains("#n1 "), "{first}");
    assert!(!first.contains("#n2 ") && !first.contains("#same "));
    let named = |keys: &str| {
        let ask = ["0094", "--for", "quote-check", "--notes", keys, "--out", &o];
        bundle(&root, &ask)
    };
    let one = named("n0,n1");
    assert_eq!(one.code, 0, "{}", one.stderr);
    assert!(root.join("out/MANIFEST.md").is_file() && !root.join("out/batch-1").exists());
    let held = std::fs::read_to_string(root.join("out/MANIFEST.md")).unwrap();
    assert!(held.contains("unit: quote-check:0094") && !held.contains("#n2 "));
    assert!(named("n0,n1,n2").stdout.contains("2 quote-check bundles"));
    assert_eq!(named("n0").code, 0);
}

// A question that is not there and a batch of notes.
#[test]
fn the_rare_paths_of_an_entry_bundle_and_a_batch() {
    let root = scratch("bundle-check-rare-batch");
    notes_citing_key_a(&root);
    let mut run = Run::new(&root);
    let e = |q: &'static str| Entry {
        q,
        out: root.join("e"),
        extra: &[],
        quotes: false,
        notes: HashSet::new(),
        for_: "all",
        owed: String::new(),
        bare: false,
        images: &[],
    };
    assert_eq!(entry_bundle(&mut run, &root, &e("0777")).unwrap(), 2);
    let rows = vec![Unit {
        slug: "quote-check:0094.drawing#d".to_owned(),
        occasion: String::new(),
        fingerprint: String::new(),
        reading: String::new(),
        links: None,
    }];
    let entry = |out: PathBuf, notes: HashSet<String>, owed: String, bare: bool| Entry {
        q: "0094",
        out,
        extra: &[],
        quotes: false,
        notes,
        for_: "quote-check",
        owed,
        bare,
        images: &[],
    };
    let batches = vec![vec!["k".to_owned()], vec!["t".to_owned()]];
    assert_eq!(
        batched(
            &mut run,
            &root,
            &batches,
            &rows,
            (&root.join("bb"), "quote-check", false),
            &entry,
            ""
        )
        .unwrap(),
        0
    );
    assert!(run.out.contains("2 batches"));
}

// The quote-verbatim helper alone failing fails a quote-check bundle with its code.
#[test]
fn a_quote_check_bundle_whose_quote_helper_fails() {
    let root = scratch("bundle-check-rare-quote");
    notes_citing_key_a(&root);
    let o = root.join("out").to_string_lossy().into_owned();
    put(
        &root,
        "stub-answer.json",
        r#"{"code": 6, "only": "quote_verbatim", "text": "said"}"#,
    );
    assert_eq!(
        bundle(
            &root,
            &[
                "0094",
                "--for",
                "quote-check",
                "--not-owed-ok",
                "an audit asked",
                "--out",
                &format!("{o}2")
            ]
        )
        .code,
        6
    );
    assert!(!root.join("out2").exists());
}

// Asserts RECORD_CHECKS_OWED_BY_WORDS.stale_tree_bundle_refused.
// A tree behind `develop` on a file it bundles is refused and the bundle not left; `develop` ahead elsewhere, or the tree holding
// `develop`'s words already, bundles.
#[test]
fn a_tree_behind_develop_on_a_bundled_file_is_refused() {
    use crate::record::testkit::PAGE;
    use karo_gate_core::ci::fixtures::{commit_all, git};
    let root = scratch("bundle-check-behind");
    edit_everything(&root);
    let dev = root.join("dev-tree");
    let d = dev.to_string_lossy().into_owned();
    git(
        &root,
        &["worktree", "add", "-q", "-b", "develop", &d, "HEAD"],
    );
    put(&dev, "README.md", "elsewhere\n");
    let _ = commit_all(&dev, "develop moves elsewhere");
    let o = root.join("out").to_string_lossy().into_owned();
    let elsewhere = bundle(&root, &["0094", "--out", &o, "--no-quotes"]);
    assert_eq!((elsewhere.code, elsewhere.stderr.as_str()), (0, ""));
    let took = "<h2 id=\"t\">Trade routes</h2>\n<p>Develop's words.</p>\n";
    put(&dev, PAGE, took);
    let _ = commit_all(&dev, "develop edits the page");
    let behind = bundle(&root, &["0094", "--out", &o, "--no-quotes"]);
    assert_eq!(behind.code, 1);
    assert!(behind.stderr.contains("check-bundle: REFUSED - this tree lacks develop's tip for 1 file it bundles: research/questions/0094-trade.html"), "{}", behind.stderr);
    assert!(
        behind.stderr.contains("git -C ") && behind.stderr.contains(" merge develop"),
        "{}",
        behind.stderr
    );
    assert!(!root.join("out/MANIFEST.md").exists());
    put(&root, PAGE, took);
    let synced = bundle(&root, &["0094", "--out", &o, "--no-quotes"]);
    assert_eq!(synced.code, 0, "{}", synced.stderr);
}
