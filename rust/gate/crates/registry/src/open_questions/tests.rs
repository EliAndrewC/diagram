// The open-questions report over a scratch record.

use super::{citations, cli, draws, run, visible};
use karo_gate_core::checks::scratch;
use karo_gate_core::ci::fixtures::{commit_all, git, put};

const Q: &str = "research/questions";

fn args(list: &[&str]) -> Vec<String> {
    list.iter().map(|s| (*s).to_owned()).collect()
}

fn record() -> karo_os::tempdir::TempDir {
    let root = scratch("registry-open");
    git(&root, &["init", "-q"]);
    git(&root, &["config", "user.email", "t@t"]);
    git(&root, &["config", "user.name", "t"]);
    let first = format!("{Q}/{}-a.html", "0001");
    crate::testkit::modals(&root, &first);
    put(&root, &first, "<h2 id=\"paddies-wet\">Are paddies wet? <em>Yes</em></h2>\n<!-- tags: subject=farming; level=x -->\n<p>One is a GUESS. Two follows. (A GUESS again.) x</p>\n<p>A GUESS. A GUESS.</p>\n<p>See <a href=\"0002-b.html#b-dry\">b</a> and <a href=\"#paddies-wet\">self</a> and <a href=\"0009-z.html#nowhere\">z</a>. A claim here.<sup class=\"fn\" data-note=\"n1\"></sup> more</p>\n<!-- a GUESS in a comment -->\n");
    put(&root, &format!("{Q}/0001-a.notes.html"), "<ol><li data-note=\"n1\">no publicly readable source <!-- c --></li>\n<li data-note=\"n2\">no publicly readable source; settled 2026-01-02</li>\n<li data-note=\"n3\">a source</li></ol>\n");
    put(
        &root,
        &format!("{Q}/0002-b.html"),
        "<h2 id=\"b-dry\">B dry</h2>\n<p>The shares are GUESSES.</p>\n",
    );
    put(
        &root,
        &format!("{Q}/0002-b.drawing.html"),
        "<h2 id=\"b-drawn\">How B is drawn</h2>\n<p>Drawn by GUESS.</p>\n",
    );
    put(
        &root,
        &format!("{Q}/0003-c.html"),
        "<p>no heading GUESS</p>\n",
    );
    put(
        &root,
        &format!("{Q}/0004-quiet.html"),
        "<h2 id=\"quiet\">Quiet</h2>\n<!-- tags: subject=money -->\n<p>Nothing open.</p>\n",
    );
    put(&root, &format!("{Q}/x.html"), "<h2 id=\"x\">X GUESS</h2>\n");
    // a drawing page with no research page beside it; a page whose heading is no h2, which a kind names; a heading of no word
    put(
        &root,
        &format!("{Q}/0010-lone.drawing.html"),
        "<h2 id=\"lone\">Lone GUESS</h2>\n",
    );
    put(
        &root,
        &format!("{Q}/0011-three.html"),
        "<h3 id=\"h-three\">Three</h3>\n",
    );
    put(
        &root,
        &crate::about::modal_rel(&crate::kinds::HAMLET_REGISTRY, "byre"),
        &crate::testkit::modal("byre", &format!("{Q}/0011-three.html")),
    );
    // a question a building-map kind alone names
    put(
        &root,
        &format!("{Q}/0013-sheet.html"),
        "<h2 id=\"sheet-only\">Sheet only</h2>\n<p>A GUESS.</p>\n",
    );
    put(
        &root,
        &crate::about::modal_rel(&crate::kinds::SHEET_REGISTRY, "well"),
        &crate::testkit::modal("well", &format!("{Q}/0013-sheet.html")),
    );
    put(
        &root,
        &format!("{Q}/0012-q.html"),
        "<h2 id=\"q-12\">?</h2>\n<p>A GUESS.</p>\n",
    );
    // the first question cited by its page twice on a line, its drawing page, and the second by its number, which is both its pages; a
    // tooling crate's citation is no map feature
    put(
        &root,
        "rust/phases/src/x.rs",
        &format!("// {Q}/{0}-a.html, {Q}/{0}-a.html\n// {Q}/{0}-a.drawing.html\n// research question {1}\n", "0001", "0002"),
    );
    put(
        &root,
        "rust/gate/src/y.rs",
        &format!("// {Q}/{}-lone.drawing.html\n", "0010"),
    );
    put(
        &root,
        "docs/notes.md",
        "a GUESS line\nnone\n  GUESSES too  \n",
    );
    put(&root, "tests/t.py", "GUESS\n");
    put(&root, ".tooling/logs/review-ledger/2026-12.md", "GUESS\n");
    put(&root, "ABOUT", "GUESS at the root\n");
    std::fs::write(root.join("blob.bin"), [0xff, 0x00]).unwrap();
    commit_all(&root, "the record");
    root
}

#[test]
fn every_guess_and_absence_with_the_features_it_touches() {
    let root = record();
    let text = run(&root).unwrap();
    // the question pages' paths built from parts, so the research-pointer check reads no fixture here
    let first = format!("## Are paddies wet? Yes\n   {Q}/{}-a.html\n", "0001");
    let second = format!(
        "## B dry\n   {Q}/{}-b.html\n   map features: alder (through 'Are paddies wet? Yes'); ",
        "0002"
    );
    let sheet = format!(
        "## Sheet only\n   {Q}/{}-sheet.html\n   map features: sheet/well; ",
        "0013"
    );
    for want in [
        "OPEN RESEARCH QUESTIONS - read from the record and the tracked files now (feature 285)\n\n",
        "page                               questions  guesses  absences  settled\n",
        "farming                                    1        3         1        1\n",
        "untagged                                   5        5         0        0\n",
        "TOTAL                                      6        8         1        1\n",
        "GUESS lines outside the record: 3 (ABOUT 1, docs 2)\n",
        "subject: farming\n",
        first.as_str(),
        "   - GUESS: One is a GUESS.\n   - GUESS: (A GUESS again.) x\n   - GUESS: A GUESS.\n",
        "   - UNSOURCED: A claim here.\n       no publicly readable source\n",
        "   - UNSOURCED (searched twice, settled): (the claim is not marked in the text)\n       no publicly readable source; settled 2026-01-02\n",
        second.as_str(),
        "## How B is drawn\n",
        sheet.as_str(),
        "   map features: no map feature found depending on it\n",
        "GUESSES MARKED OUTSIDE THE RECORD\n",
        "\nABOUT\n   1: GUESS at the root\n",
        "\ndocs/notes.md\n   1: a GUESS line\n   3: GUESSES too\n",
    ] {
        assert!(text.contains(want), "{want}\n---\n{text}");
    }
    // the first question's features: every kind names it, and the engine line citing its own page
    let features = text
        .lines()
        .find(|l| l.starts_with("   map features: alder; "))
        .unwrap();
    assert!(features.ends_with("; rust/phases/src/x.rs:1"));
    assert_eq!(features.matches("x.rs").count(), 1, "{features}");
    // the second's research page after its classes, and its drawing page with no class, both by the number
    assert!(text.contains("; rust/phases/src/x.rs:3\n"));
    assert!(text.contains(
        "-b.drawing.html\n   map features: rust/phases/src/x.rs:3\n   - GUESS: Drawn by GUESS."
    ));
    assert!(
        !text.contains("Quiet") && !text.contains("tests/t.py") && !text.contains("review-ledger")
    );
}

#[test]
fn the_command_line() {
    let root = record();
    let r = root.to_string_lossy().into_owned();
    assert!(cli(&args(&[&format!("--root={r}")]))
        .stdout
        .starts_with("OPEN RESEARCH QUESTIONS"));
    assert_eq!(cli(&args(&[])).code, 2);
}

#[test]
fn a_registry_that_does_not_load_fails_the_report() {
    let root = record();
    let r = root.to_string_lossy().into_owned();
    std::fs::remove_file(root.join(crate::about::modal_rel(
        &crate::kinds::HAMLET_REGISTRY,
        "byre",
    )))
    .unwrap();
    let failed = cli(&args(&["--root", &r]));
    assert_eq!(
        (failed.code, failed.stderr.as_str()),
        (
            1,
            "ValueError: Byre: the explanation is the docstring, and there is none\n"
        )
    );
}

#[test]
fn the_sources_that_say_what_the_maps_draw() {
    for path in [
        "rust/phases/src/seat.rs",
        "rust/building_maps/src/audit/checks.rs",
        "map-data/buildings/drawing/part-1.md",
        "map-data/interactive/assets/modals/sheet/bath.md",
        "map-data/interactive/assets/modals/choice/intake--weir.md",
    ] {
        assert!(draws(path), "{path}");
    }
    for path in [
        "rust/gate/crates/registry/src/headings.rs",
        "rust/maps/reviews/src/lib.rs",
        "rust/parked/src/law.rs",
        "rust/phases/src/seat/tests.rs",
        "rust/building_maps/src/caption_place/tests/angles.rs",
        "rust/phases/Cargo.toml",
        "map-data/buildings/CLAUDE.md",
        "map-data/interactive/assets/modals/hamlet/byre.md",
        "map-data/interactive/assets/place.json",
        "docs/notes.md",
    ] {
        assert!(!draws(path), "{path}");
    }
}

#[test]
fn a_number_is_a_question_s_only_where_it_stands_alone_with_its_zero() {
    let text = "the 0097's row, (0106).\n0.0123 #0123 1200 00971 0098-to 0098.5\n";
    let got = citations(&[("a.rs".to_owned(), text.to_owned())]);
    let mut keys: Vec<&str> = got.keys().map(String::as_str).collect();
    keys.sort_unstable();
    assert_eq!(keys, ["0097", "0106"]);
    assert_eq!(got["0097"], ["a.rs:1"]);
}

#[test]
fn a_page_s_visible_text() {
    assert_eq!(visible("<p>a <!-- b --> <b>c</b>\n d</p>"), "a c d");
}
