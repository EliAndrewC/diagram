// Applying a check's EDIT and GLOSSARY blocks, and the round's settling, every branch on a scratch record.

use std::path::Path;

use l7r_gate_core::record::testkit::{held as record, put, PAGE};

use super::{blocks, Block};

mod rare;
mod rerun;
mod rounds;
mod settled;
mod variants;

const ONCE: &str = "<p>A short way apart.<sup class=\"fn\" data-note=\"k\"></sup> More here.</p>";

// A scratch record's own file, spelled so the pointer check does not read it as a built page of the real record.
pub(super) fn scratch(name: &str) -> String {
    format!("research/{name}.html")
}

pub(super) fn edit(path: &str, old: &str, new: Option<&str>) -> String {
    let mut s = format!("EDIT {path}\n<<<\n{old}\n===\n");
    if let Some(n) = new {
        s.push_str(n);
        s.push('\n');
    }
    s + ">>>\n"
}

pub(super) fn run(root: &Path, reply: &str, extra: &[&str]) -> l7r_gate_core::Reply {
    put(root, "reply.md", reply);
    let mut args = vec![
        "reply.md".to_owned(),
        "--root".to_owned(),
        root.to_string_lossy().into_owned(),
    ];
    args.extend(extra.iter().map(|s| (*s).to_owned()));
    // the test's own environment: its round settles into its own store, never a session's exported one
    super::cli_in(&args, &l7r_text::env::Rooted::with(root, &[]))
}

pub(super) fn page(root: &Path) -> String {
    std::fs::read_to_string(root.join(PAGE)).unwrap()
}

#[test]
fn the_blocks_of_a_reply_in_its_order() {
    let reply = format!("  GLOSSARY  t | a, -, b | the def  \n{}   EDIT `x.html`\n   <<<\n   old\n   ===\n\n   >>>\n", edit("p", "o", Some("n")));
    let found = blocks(&reply);
    assert_eq!(found.len(), 3);
    assert!(
        matches!(&found[0], Block::Glossary(t) if t.n == 1 && t.term == "t" && t.variants == ["a", "b"] && t.def == "the def")
    );
    assert!(matches!(&found[1], Block::Edit(e) if e.n == 2 && e.path == "p" && !e.brk));
    assert!(
        matches!(&found[2], Block::Edit(e) if e.n == 3 && e.path == "x.html" && e.old == "old" && e.new.is_empty() && e.brk)
    );
}

#[test]
fn each_edit_is_applied_once_or_refused() {
    // Asserts HOUSE_STYLE_CORRECTED.tool_writes_corrected.
    let root = record("apply-edits-each");
    let kyakhta = ONCE.replace("apart", "apart, the col\u{6f}ur of it");
    let said = run(
        &root,
        &format!(
            "quote-check: 0094 - 1 finding\n{}",
            edit(PAGE, ONCE, Some(&kyakhta))
        ),
        &[],
    );
    assert_eq!(said.code, 0, "{}", said.stdout);
    // styled in the house spelling
    assert!(page(&root).contains("the color of it"));
    assert!(said
        .stdout
        .contains("  1. applied to 0094-trade.html   (research/questions/0094-trade.html)"));
    assert!(
        said.stdout
            .contains("apply-edits: the quote-check round's own EDITs, applied verbatim:")
            || said.stdout.contains("apply-edits: 1 block(s), 0 refused")
    );
    let refused = run(
        &root,
        &format!(
            "quote-check: x\n{}{}{}",
            edit(PAGE, "<p", Some("q")),
            edit("Makefile", "a", Some("b")),
            edit(&scratch("none"), "a", Some("b"))
        ),
        &[],
    );
    assert_eq!(refused.code, 1);
    assert!(
        refused
            .stdout
            .contains("REFUSED - the old text occurs 3 times in 0094-trade.html, not once"),
        "{}",
        refused.stdout
    );
    assert!(refused.stdout.contains("REFUSED - Makefile is not under research/, l7r/diagram/interactive/assets/modals/, l7r/diagram/interactive/classes/ or l7r/diagram/interactive/compound_kinds/"));
    assert!(refused
        .stdout
        .contains(&format!("REFUSED - no file {}", scratch("none"))));
}

// An EDIT whose new text sits inside a quotation in its file keeps the source's spelling: the house style stops at the quotation
// the file holds around it, not only at one the new text carries itself. A new text outside any quotation is still styled.
#[test]
fn a_quoted_source_s_spelling_is_kept_where_the_file_quotes_it() {
    // Asserts HOUSE_STYLE_CORRECTED.tool_writes_corrected.
    let root = record("apply-edits-quoted");
    let brit = "cent\u{72}e";
    let quoted = ONCE.replace(
        "A short way apart.",
        "Ng: \"Amoy was the center of their overseas trade.\"",
    );
    assert_eq!(
        run(
            &root,
            &format!("quote-check: x\n{}", edit(PAGE, ONCE, Some(&quoted))),
            &[]
        )
        .code,
        0
    );
    let said = run(
        &root,
        &format!(
            "source-reader: x\n{}{}",
            edit(
                PAGE,
                "was the center of",
                Some(&format!("was the {brit} of"))
            ),
            edit(PAGE, "More here.", Some("More col\u{6f}ur here."))
        ),
        &[],
    );
    assert_eq!(said.code, 0, "{}", said.stdout);
    let got = page(&root);
    let kept = got.contains(&format!("\"Amoy was the {brit} of their overseas trade.\""));
    assert!(kept, "{got}");
    assert!(got.contains("More color here."));
}

// The parts of the edits' test after its first are tests of their own, each on a record of its own, because a round with EDITs
// runs many git processes and one test of them all takes longer than the tenth of a second a test may. Each part starts from the
// record as the parts before it left the lines it reads.

#[test]
fn an_edit_applied_twice_is_said_already_applied() {
    let root = record("apply-edits-again");
    let again = run(
        &root,
        &format!(
            "quote-check: x\n{}",
            edit(PAGE, "way apart", Some("way apart, then"))
        ),
        &[],
    );
    assert!(again.stdout.contains("applied to"));
    let applied = run(
        &root,
        &format!(
            "quote-check: x\n{}",
            edit(PAGE, "way apart", Some("way apart, then"))
        ),
        &[],
    );
    assert!(applied
        .stdout
        .contains("already applied to 0094-trade.html"));
}

#[test]
fn an_edit_with_no_new_text_takes_its_line_out() {
    let root = record("apply-edits-cut");
    let line = "<p>An unmarked claim.</p>";
    run(
        &root,
        &format!("record-format: 0094\n{}", edit(PAGE, line, None)),
        &[],
    );
    assert!(!page(&root).contains(line) && !page(&root).contains("\n\n"));
}

#[test]
fn an_edit_with_no_new_text_inside_a_line_takes_the_text_out() {
    let root = record("apply-edits-cut-inside");
    run(
        &root,
        &format!("record-format: 0094\n{}", edit(PAGE, "More here.", None)),
        &[],
    );
    // the text alone is cut, and the line around it stays
    assert!(!page(&root).contains("More here."), "{}", page(&root));
}

#[test]
fn an_edit_to_an_empty_new_line_leaves_the_line() {
    let root = record("apply-edits-empty");
    run(
        &root,
        &format!("record-format: 0094\n{}", edit(PAGE, "A short", Some(""))),
        &[],
    );
    assert!(page(&root).contains("<p>\n\n way apart"), "{}", page(&root));
}

#[test]
fn a_file_s_whole_text_edited_to_nothing_leaves_its_newline() {
    let root = record("apply-edits-whole");
    put(&root, "solo.html", "x");
    put(&root, &scratch("solo"), "whole\n");
    run(
        &root,
        &format!(
            "record-format: x\n{}",
            edit(&scratch("solo"), "whole", Some(""))
        ),
        &[],
    );
    assert_eq!(
        std::fs::read_to_string(root.join(scratch("solo"))).unwrap(),
        "\n"
    );
}

#[test]
fn a_glossary_block_reserves_its_file() {
    let root = record("apply-edits-terms");
    put(
        &root,
        "l7r/diagram/interactive/assets/glossary/00000/0010-kiln.json",
        "{\"term\": \"Kiln\"}",
    );
    let said = run(&root, "record-format: 0094\nGLOSSARY kiln | | already\nGLOSSARY new term | new terms, new term | a def\n", &[]);
    assert!(said
        .stdout
        .contains("1. skipped - 'kiln' is already a glossary term"));
    assert!(said.stdout.contains("2. added 0020-new term.json"));
    assert!(said
        .stdout
        .ends_with("apply-edits: 2 block(s), 0 refused - then `make glossary`\n"));
    let dry = run(
        &root,
        "record-format: 0094\nGLOSSARY other | | d\n",
        &["--dry-run"],
    );
    assert!(
        dry.stdout.contains("would add a file for 'other'")
            && dry.stdout.contains("(dry run, nothing written)")
    );
    std::fs::create_dir_all(root.join(".tooling")).unwrap();
    std::fs::write(root.join(".tooling/prefixes.jsonl"), "[1]\n").unwrap();
    std::fs::write(
        root.join("l7r/diagram/interactive/assets/glossary/00000/0030-bad.json"),
        "{",
    )
    .unwrap();
    assert_eq!(
        run(&root, "record-format: 0094\nGLOSSARY x | | d\n", &[]).code,
        1
    );
}

#[test]
fn a_modal_form_edit_keeps_what_research_fixed() {
    let root = record("apply-edits-modal");
    put(
        &root,
        "l7r/diagram/interactive/assets/modals/classes/x.md",
        "About: a fixed fact.\n",
    );
    let said = run(
        &root,
        &format!(
            "modal-form: x - 1 finding\n{}",
            edit(
                "l7r/diagram/interactive/assets/modals/classes/x.md",
                "a fixed fact",
                Some("a fact")
            )
        ),
        &[],
    );
    assert!(said.stdout.contains("applied to x.md"), "{}", said.stdout);
    let missing = run(
        &root,
        &format!(
            "modal-form: x\n{}",
            edit(
                "l7r/diagram/interactive/assets/modals/classes/none.md",
                "a",
                Some("b")
            )
        ),
        &[],
    );
    assert!(missing.stdout.contains("REFUSED - no file"));
}

// The registry's fragments the record-format prepass assembles (the testkit's registry has neither front nor tail).
pub(super) fn assemblable(root: &Path) {
    put(root, "research/sources/_front.html", "<h1>Sources</h1>\n");
    put(root, "research/sources/_tail.html", "\n");
    put(
        root,
        "research/sources/010-works-cited/00000/0001-key-a.html",
        "<h3 id=\"key-a\"><code>key-a</code></h3>\n<p>Write-up A.</p>\n",
    );
    let _ = std::fs::remove_file(root.join("research/sources/010-works-cited/README.md"));
}

// A reply holding an EDIT line the parser cannot read is refused whole, the line and the form named: its readable blocks are
// never applied with the unread one dropped.
#[test]
fn a_reply_with_an_unread_edit_is_refused_and_applies_nothing() {
    let root = record("apply-edits-unread");
    let before = page(&root);
    let changed = ONCE.replace("apart", "apart, near");
    let unread = format!("EDIT `{PAGE}` (TRUTH)\n<<<\nMore here.\n===\nMore.\n>>>\n");
    let said = run(
        &root,
        &format!(
            "quote-check: 0094 - 2\n{}{unread}",
            edit(PAGE, ONCE, Some(&changed))
        ),
        &[],
    );
    assert_eq!(said.code, 2, "{said:?}");
    assert!(
        said.stderr
            .contains("line 8: EDIT `research/questions/0094-trade.html` (TRUTH)")
            && said.stderr.contains("EDIT [(CATEGORY)] <path>")
    );
    assert_eq!(page(&root), before);
}

// Catches an EDIT refused as outside the record's folders once a pop-up's path resolves through the link to `map-data/`.
#[test]
fn a_pop_up_is_edited_by_either_path_over_the_map_data_s_move() {
    use l7r_gate_core::record::testkit::WELL;
    let root = record("apply-edits-moved");
    l7r_gate_core::record::testkit::git_held(&root);
    let new = l7r_text::map_data::other(WELL).unwrap();
    std::fs::rename(root.join("l7r/diagram"), root.join("map-data")).unwrap();
    std::os::unix::fs::symlink("../map-data", root.join("l7r/diagram")).unwrap();
    put(&root, &new, "About: one two.\n");
    for (path, old, text) in [(WELL, "one", "three"), (new.as_str(), "two", "four")] {
        let said = run(
            &root,
            &format!("modal-research: x\n{}", edit(path, old, Some(text))),
            &[],
        );
        assert!(!said.stdout.contains("REFUSED"), "{}", said.stdout);
    }
    let now = std::fs::read_to_string(root.join(&new)).unwrap();
    assert_eq!(now, "About: three four.\n");
}
