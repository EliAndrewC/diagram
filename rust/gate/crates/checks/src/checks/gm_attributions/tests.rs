// The check, on scratch trees: a constructed page comment and a constructed claim, each naming a ruling of the GM's.

use std::path::Path;

use super::{cli, comments, may_name, NAMES};
use crate::checks::tests::{put, repo};

fn run(root: &Path, mode: &[&str]) -> crate::checks::Outcome {
    let mut args: Vec<String> = mode.iter().map(|s| (*s).to_owned()).collect();
    args.push(root.display().to_string());
    cli(&args)
}

const PAGE: &str = "research/questions/0001-a.drawing.html";
const RUST: &str = "rust/phases/src/x.rs";

// A page whose second comment attributes a rule to the GM with no record, and a claim that does the same.
fn tree(tag: &str) -> karo_os::tempdir::TempDir {
    let root = repo(tag);
    put(&root, PAGE, "<p>the GM's ruling in prose is not a comment</p>\n<!-- Grounds: a source -->\n<!-- the GM's ruling, 2026-07:\n dry plots are rectangles -->\n");
    put(&root, RUST, "// Research:\n//     square - CANON: the GM's ruling of 2026-07-25\n//     plain - research/questions/0001-a.drawing.html: the GM's ruling, not CANON\n");
    put(
        &root,
        "rust/gate/src/t.rs",
        "\"x - CANON: the GM's ruling\"\n",
    );
    put(
        &root,
        "rust/shop/stock/src/t.rs",
        "\"x - CANON: the GM's ruling\"\n",
    );
    put(
        &root,
        ".settings/project/names.toml",
        "[lists]\ntools = [\"rust/shop\"]\n",
    );
    put(&root, ".settings/x", "");
    put(
        &root,
        "research/questions/notes.md",
        "<!-- the GM's ruling, not a page -->\n",
    );
    root
}

// Asserts GM_ATTRIBUTION_NAMES_HIS_WORDS.record_named.
#[test]
fn an_attribution_with_no_record_is_refused_where_it_stands() {
    let root = tree("gma-red");
    let out = run(&root, &[]);
    assert_eq!(out.code, 1);
    assert!(out.stderr.contains(&format!(
        "{PAGE}:3: a comment names a ruling of the GM's (\"the GM's ruling\")"
    )));
    assert!(out.stderr.contains(&format!("{RUST}:2: a claim")));
    assert!(out.stderr.contains(
        "F498/request.md (the feature's number), F498/gm-review.jsonl (a make gm-reviewed row) or a dated F498/rulings-YYYY-MM-DD.md"
    ));
    assert_eq!(out.stderr.lines().count(), 2);
}

// Asserts GM_ATTRIBUTION_NAMES_HIS_WORDS.record_named.
#[test]
fn a_pointer_that_resolves_backs_it_and_one_that_does_not_is_named() {
    let root = tree("gma-ptr");
    put(&root, PAGE, "<!-- the GM's ruling (specs/open/features/001-a/request.md) -->\n<!-- GM, 2026-08-11 (specs/open/features/002-b/gm-review.jsonl) -->\n");
    put(
        &root,
        RUST,
        "//     square - CANON: the GM ruled it, specs/open/features/002-b/gm-review.jsonl\n",
    );
    put(&root, "specs/open/features/002-b/gm-review.jsonl", "{}");
    let out = run(&root, &[]);
    assert_eq!(out.code, 1);
    assert!(out
        .stderr
        .contains("(specs/open/features/001-a/request.md does not exist)"));
    assert_eq!(out.stderr.lines().count(), 1);
    put(&root, "specs/open/features/001-a/request.md", "his words");
    assert_eq!(run(&root, &[]).code, 0);
    // a split request's part backs it as request.md does
    put(
        &root,
        PAGE,
        "<!-- the GM's ruling (specs/open/features/001-a/request/02-the-pilot.md) -->\n",
    );
    assert!(run(&root, &[])
        .stderr
        .contains("(specs/open/features/001-a/request/02-the-pilot.md does not exist)"));
    put(
        &root,
        "specs/open/features/001-a/request/02-the-pilot.md",
        "his words",
    );
    assert_eq!(run(&root, &[]).code, 0);
    // a feature in the open or closed folder is pointed at as a flat one is
    let moved = "specs/closed/features/004-d/request.md";
    put(
        &root,
        PAGE,
        &format!("<!-- the GM's ruling ({moved}) -->\n"),
    );
    assert!(run(&root, &[])
        .stderr
        .contains(&format!("({moved} does not exist)")));
    put(&root, moved, "his words");
    assert_eq!(run(&root, &[]).code, 0);
    // by the feature's number, a file that stands and one that does not
    for (file, code) in [
        ("request.md", 0),
        ("request/02-the-pilot.md", 0),
        ("gm-review.jsonl", 1),
    ] {
        put(
            &root,
            PAGE,
            &format!("<!-- the GM's ruling (F001/{file}) -->\n"),
        );
        assert_eq!(run(&root, &[]).code, code, "{file}");
    }
}

// Would catch: the folder of rulings deleted by 503 T73 still taken as a record of his words, so a new pointer at it would pass and
// lead its reader to nothing.
// Asserts GM_ATTRIBUTION_NAMES_HIS_WORDS.record_named.
#[test]
fn the_deleted_rulings_folder_backs_nothing() {
    let root = tree("gma-part");
    put(&root, RUST, "");
    for old in ["docs/gm-rulings.md", "docs/gm-rulings/part-2.md"] {
        put(&root, PAGE, &format!("<!-- the GM's ruling ({old}) -->\n"));
        put(&root, old, "his words");
        let out = run(&root, &[]);
        assert_eq!(out.code, 1, "{old}");
        assert!(out.stderr.contains("rulings-YYYY-MM-DD.md"), "{old}");
    }
}

// The GM's verbatim words also stand in a feature's dated rulings file; a file that quotes him second-hand backs nothing.
// Asserts GM_ATTRIBUTION_NAMES_HIS_WORDS.record_named.
// Asserts GM_ATTRIBUTION_NAMES_HIS_WORDS.second_hand_refused.
#[test]
fn a_dated_rulings_file_backs_it_and_a_second_hand_file_does_not() {
    let root = tree("gma-rulings");
    put(&root, RUST, "");
    for held in [
        "audit.md",
        "tasks.md",
        "rulings-notes.md",
        "rulings-2026-09-28.md",
    ] {
        put(
            &root,
            &format!("specs/open/features/269-b/{held}"),
            "> his words",
        );
    }
    for second_hand in ["audit.md", "tasks.md", "rulings-notes.md"] {
        put(
            &root,
            PAGE,
            &format!("<!-- the GM's ruling (specs/open/features/269-b/{second_hand}) -->\n"),
        );
        let out = run(&root, &[]);
        assert_eq!(out.code, 1, "{second_hand}");
        assert!(!out.stderr.contains("does not exist"), "{second_hand}");
    }
    put(
        &root,
        PAGE,
        "<!-- the GM's ruling (specs/open/features/270-c/rulings-2026-09-28.md) -->\n",
    );
    assert!(run(&root, &[])
        .stderr
        .contains("(specs/open/features/270-c/rulings-2026-09-28.md does not exist)"));
    put(
        &root,
        PAGE,
        "<!-- the GM's ruling (specs/open/features/269-b/rulings-2026-09-28.md) -->\n",
    );
    assert_eq!(run(&root, &[]).code, 0);
}

// A day of rulings past the size bar is split into parts (503 T64, S1709). Would catch: a pointer to a part refused though it holds his
// words, one to a part that is not there passed, or any other file of that folder taken for a part.
// Asserts GM_ATTRIBUTION_NAMES_HIS_WORDS.record_named.
#[test]
fn a_part_of_a_dated_rulings_file_backs_it() {
    let root = tree("gma-rulings-part");
    put(&root, RUST, "");
    let day = "specs/open/features/503-c/rulings-2026-11-26";
    put(&root, &format!("{day}/part-2.md"), "his words");
    put(&root, &format!("{day}/notes.md"), "a session's words");
    let page = |file: &str| {
        put(&root, PAGE, &format!("<!-- the GM's ruling ({file}) -->\n"));
        run(&root, &[])
    };
    assert_eq!(page(&format!("{day}/part-2.md")).code, 0);
    assert_eq!(page("F503/rulings-2026-11-26/part-2.md").code, 0);
    let missing = page(&format!("{day}/part-3.md"));
    assert_eq!(missing.code, 1);
    assert!(missing.stderr.contains("part-3.md does not exist)"));
    assert_eq!(page(&format!("{day}/notes.md")).code, 1);
}

// "A GM ruling" names a ruling as "the GM's ruling" does, here on a claim line.
// Asserts GM_ATTRIBUTION_NAMES_HIS_WORDS.record_named.
#[test]
fn a_gm_ruling_is_read_as_the_gms_ruling_is() {
    let root = tree("gma-a");
    put(&root, PAGE, "");
    put(
        &root,
        RUST,
        "//     dedication knob - CANON: Inari the ordinary rural dedication, a GM ruling of 2026-09-20\n",
    );
    let out = run(&root, &[]);
    assert_eq!(out.code, 1);
    assert!(out.stderr.contains(&format!(
        "{RUST}:1: a claim names a ruling of the GM's (\"a GM ruling\")"
    )));
}

// Asserts GM_ATTRIBUTION_NAMES_HIS_WORDS.record_named.
// Asserts TARGET_TIME_RATCHETED.quick_on_the_run.
#[test]
fn each_naming_form_is_matched_and_a_plain_mention_is_not() {
    for said in [
        "the GM's catch",
        "The GM's words",
        "the GM's decisions",
        "the GM ruled",
        "GM 2026-07-21",
        "the GM, 2026-08",
        "the GM's rule of",
        "the GM's doctrine",
        "the GM's correction",
        "a GM ruling of 2026-09-20",
        "A GM decision",
    ] {
        assert!(NAMES.is_match(said).unwrap(), "{said}");
        // Would catch: a form the pattern takes that the look before it passes over, so a ruling with no record goes unrefused
        assert!(may_name(said), "{said}");
    }
    for said in ["the GM's notes", "asked the GM", "GM review", "a GM review"] {
        assert!(!NAMES.is_match(said).unwrap(), "{said}");
    }
    // a bad command line is told
    assert_eq!(cli(&["--nope".to_owned()]).code, 2);
    assert_eq!(cli(&["a".to_owned(), "b".to_owned()]).code, 2);
}

// A procedure document's prose line is read, not only its CANON claim lines; a line that says no record of the GM's words backs it is not
// his.
// Asserts GM_ATTRIBUTION_NAMES_HIS_WORDS.record_named.
// Asserts GM_ATTRIBUTION_NAMES_HIS_WORDS.disclaimer_passes.
#[test]
fn a_procedure_docs_prose_line_is_read_and_a_disclaimer_is_not_an_attribution() {
    let root = tree("gma-prose");
    put(&root, PAGE, "");
    put(&root, RUST, "");
    let doc = "map-data/buildings/drawing.md";
    put(
        &root,
        doc,
        "# Sheets\n\nNorth at top (GM 2026-07).\nsheet - CANON (GM 2026-08)\n",
    );
    let out = run(&root, &[]);
    assert_eq!(out.code, 1);
    assert!(out.stderr.contains(&format!(
        "{doc}:3: a prose line names a ruling of the GM's (\"GM 2026-07\")"
    )));
    // a CANON line of a procedure doc is read as the claim it is
    assert!(out.stderr.contains(&format!("{doc}:4: a claim")));
    assert_eq!(out.stderr.lines().count(), 2);
    let programs = "map-data/buildings/programs/magistracies.md";
    put(&root, programs, "    tub - CANON: GM 2026-07\n");
    let out = run(&root, &[]);
    assert!(out.stderr.contains(&format!(
        "{programs}:1: a claim names a ruling of the GM's (\"GM 2026-07\")"
    )));
    put(
        &root,
        doc,
        "North at top (this project's rule of 2026-07, which no record of the GM's words backs).\n",
    );
    put(
        &root,
        "map-data/buildings/programs/magistracies.md",
        "a tub (the GM's words, specs/open/features/003-c/request.md)\n",
    );
    put(&root, "specs/open/features/003-c/request.md", "his words");
    assert_eq!(run(&root, &[]).code, 0);
}

// A split procedure document's parts are read with its head, each line at its own file and line.
// Asserts GM_ATTRIBUTION_NAMES_HIS_WORDS.record_named.
#[test]
fn a_split_procedure_document_s_parts_are_read() {
    let root = tree("gma-split");
    put(&root, PAGE, "");
    put(&root, RUST, "");
    put(
        &root,
        "map-data/buildings/drawing.md",
        "# Sheets\n\n## Parts\n",
    );
    let part = "map-data/buildings/drawing/part-1.md";
    put(
        &root,
        part,
        "# Sheets - part 1 of 1\n\nNorth at top (GM 2026-07).\n",
    );
    put(
        &root,
        "map-data/buildings/drawing/notes.txt",
        "GM 2026-07\n",
    );
    let out = run(&root, &[]);
    assert_eq!(out.code, 1);
    assert!(out.stderr.contains(&format!(
        "{part}:3: a prose line names a ruling of the GM's (\"GM 2026-07\")"
    )));
    assert_eq!(out.stderr.lines().count(), 1, "{}", out.stderr);
}

// Would catch: a comment that runs over lines, stands beside another or opens inside one read otherwise than HTML reads it, or an
// unclosed one read as a comment.
// Asserts GM_ATTRIBUTION_NAMES_HIS_WORDS.record_named.
// Asserts TARGET_TIME_RATCHETED.quick_on_the_run.
#[test]
fn each_closed_comment_is_read_whole_and_an_unclosed_one_is_not() {
    let text = "é<!--a\nb--><!-- <!-- c -->x --> <!--> d --> <!-- open";
    let read: Vec<(usize, &str)> = comments(text).collect();
    let want = [
        (2, "<!--a\nb-->"),
        (12, "<!-- <!-- c -->"),
        (33, "<!--> d -->"),
    ];
    assert_eq!(read, want);
    assert_eq!(comments("no comment --> here").count(), 0);
    assert!(!may_name("g m, G"));
}
