// The check on scratch trees: a small notes file and its ledger, each rule broken once, and the ratchet against a committed base.

use std::path::Path;

use super::{cli, judge, Tree, LEDGER, NOTES, RULINGS};
use crate::checks::tests::{based, commit, held, put};
use crate::checks::Outcome;

// A title and header with no id, a section whose passage has the session's text before and after its block, and a blockless section.
const NOTES_TEXT: &str = "# The notes\n\nHeader: what to load it for. Nothing here is decided.\n\n## His first message\n\nThe session's text before the block.\n\n<!-- item: RN-001 -->\n<!-- SOURCE: GM NOTES -->\n> First concern: builders wait on the gate.\n> Second concern: reviews repeat\n> themselves.\n<!-- END SOURCE -->\n\nThe session's note after it: measure the waits.\n\n### What the session found\n<!-- item: RN-002 -->\n\nA section with no block.\n";

fn row(id: &str, rest: &str) -> String {
    format!(
        "{{\"id\": \"{id}\", \"source\": \"{NOTES}\", \"anchor\": \"a\", {rest}\"returns\": []}}\n"
    )
}

fn ledger(rows: &[String]) -> String {
    rows.concat()
}

// The two notes rows and one kept elsewhere, all UNCOVERED.
fn plain() -> Vec<String> {
    vec![
        row("RN-001", "\"status\": \"UNCOVERED\", "),
        row("RN-002", "\"status\": \"UNCOVERED\", "),
        "{\"id\": \"RN-003\", \"source\": \"docs/x.md\", \"anchor\": \"line 1\", \"status\": \"UNCOVERED\", \"returns\": []}\n".to_owned(),
    ]
}

fn tree(tag: &str, notes: &str, rows: &[String]) -> l7r_os::tempdir::TempDir {
    let root = held(tag);
    put(&root, NOTES, notes);
    put(&root, LEDGER, &ledger(rows));
    put(&root, "docs/x.md", "the reviewer should judge x\n");
    root
}

fn run(root: &Path) -> Outcome {
    cli(&[root.display().to_string()])
}

fn refused(out: &Outcome, says: &str) {
    assert_eq!(out.code, 1, "{}", out.stdout);
    assert!(out.stderr.contains(says), "{}", out.stderr);
}

// Asserts REVIEWER_NOTE_NEVER_LOST.every_item_ledgered.
#[test]
fn the_notes_and_their_ledger_pass_the_title_s_header_needing_no_id() {
    let root = tree("pc-plain", NOTES_TEXT, &plain());
    let out = run(&root);
    assert_eq!(out.code, 0, "{}", out.stderr);
    assert_eq!(out.stdout, "check-process-coverage: 3 items (2 in the notes, 1 kept elsewhere), 3 UNCOVERED, 0 COVERED, 0 DECLINED; 0 returns; 0 UNCOVERED split children\n");
}

// Asserts REVIEWER_NOTE_NEVER_LOST.every_item_ledgered.
#[test]
fn a_block_with_no_id_is_refused_with_the_next_id() {
    let notes = NOTES_TEXT.replace("<!-- item: RN-001 -->\n", "");
    let out = run(&tree("pc-noid", &notes, &plain()[1..]));
    refused(
        &out,
        &format!("{NOTES}:9: a GM block has no id line before it - write <!-- item: RN-004 -->"),
    );
}

// Asserts REVIEWER_NOTE_NEVER_LOST.every_item_ledgered.
#[test]
fn a_blockless_section_with_no_id_is_refused() {
    let notes = NOTES_TEXT.replace("<!-- item: RN-002 -->\n", "");
    let out = run(&tree(
        "pc-nosec",
        &notes,
        &[plain()[0].clone(), plain()[2].clone()],
    ));
    refused(&out, "the section \"What the session found\" holds no GM block and has no id line after its heading");
}

// Asserts REVIEWER_NOTE_NEVER_LOST.every_item_ledgered.
#[test]
fn an_open_block_and_a_stray_closing_are_refused() {
    let notes = NOTES_TEXT.replace("<!-- END SOURCE -->\n", "");
    let out = run(&tree("pc-open", &notes, &plain()));
    refused(
        &out,
        &format!("{NOTES}:10: a GM block opened here is not closed"),
    );
    let stray = format!("{NOTES_TEXT}<!-- END SOURCE -->\n");
    refused(
        &run(&tree("pc-stray", &stray, &plain())),
        "an END SOURCE line closes no GM block",
    );
    let twice = NOTES_TEXT.replace(
        "<!-- END SOURCE -->\n",
        "<!-- item: RN-009 -->\n<!-- SOURCE: GM NOTES -->\n> more\n<!-- END SOURCE -->\n",
    );
    refused(
        &run(&tree("pc-twice", &twice, &plain())),
        &format!("{NOTES}:10: a GM block opened here is not closed before the next opening"),
    );
}

// Asserts REVIEWER_NOTE_NEVER_LOST.every_item_ledgered.
#[test]
fn an_id_line_out_of_place_or_written_twice_is_refused() {
    let moved = NOTES_TEXT.replace(
        "\nA section with no block.",
        "\n<!-- item: RN-003 -->\nA section with no block.",
    );
    refused(
        &run(&tree("pc-stray-id", &moved, &plain())),
        "the id line of RN-003 marks neither a GM block",
    );
    let twice = NOTES_TEXT.replace("<!-- item: RN-002 -->", "<!-- item: RN-001 -->");
    refused(
        &run(&tree("pc-dup-id", &twice, &plain())),
        "RN-001 is written twice (first at docs/process/reviewer-notes.md:9) - give this item a new id, RN-004",
    );
}

// The notes split into a head and `reviewer-notes/part-<n>.md`: an item in a part is read there and named by its part's line, and
// an id written in two parts is refused.
// Asserts REVIEWER_NOTE_NEVER_LOST.every_item_ledgered.
#[test]
fn an_item_in_a_part_of_the_notes_is_read_there() {
    let part = |n: u32| format!("docs/process/reviewer-notes/part-{n}.md");
    let (head, rest) = NOTES_TEXT.split_once("## His first message").unwrap();
    let root = tree("pc-parts", head, &plain());
    put(
        &root,
        &part(1),
        &format!("# The notes - part 1 of 2\n\n## His first message{rest}"),
    );
    let out = run(&root);
    assert_eq!(out.code, 0, "{}", out.stderr);
    assert!(out.stdout.contains("2 in the notes"), "{}", out.stdout);
    put(
        &root,
        &part(2),
        "# The notes - part 2 of 2\n\n## Again\n<!-- item: RN-002 -->\n\nA second time.\n",
    );
    refused(
        &run(&root),
        &format!(
            "{}:4: RN-002 is written twice (first at {}:17)",
            part(2),
            part(1)
        ),
    );
    std::fs::remove_file(root.join(part(2))).unwrap();
    let rows = &plain()[1..];
    refused(
        &run(&tree("pc-parts-norow", head, rows)),
        "RN-002 is a row of the notes whose id is written nowhere",
    );
    put(&root, LEDGER, &ledger(rows));
    refused(
        &run(&root),
        &format!("{}:7: RN-001 has no row in {LEDGER}", part(1)),
    );
}

// Asserts REVIEWER_NOTE_NEVER_LOST.every_item_ledgered.
#[test]
fn a_missing_row_a_second_row_and_an_unwritten_notes_row_are_refused() {
    let out = run(&tree("pc-norow", NOTES_TEXT, &plain()[1..]));
    refused(&out, &format!("{NOTES}:9: RN-001 has no row in {LEDGER}"));
    let mut rows = plain();
    rows.push(row("RN-002", "\"status\": \"UNCOVERED\", "));
    rows.push(row("RN-007", "\"status\": \"UNCOVERED\", "));
    let out = run(&tree("pc-tworows", NOTES_TEXT, &rows));
    refused(&out, "RN-002 has a second row (first at line 2)");
    assert!(out
        .stderr
        .contains("RN-007 is a row of the notes whose id is written nowhere"));
    let mut rows = plain();
    rows[1] = rows[1].replace(NOTES, "docs/x.md");
    refused(
        &run(&tree("pc-elsewhere", NOTES_TEXT, &rows)),
        "RN-002's row does not name",
    );
}

// Asserts REVIEWER_NOTE_NEVER_LOST.every_item_ledgered.
#[test]
fn a_row_that_is_no_object_or_has_no_id_of_the_series_is_refused() {
    let mut rows = plain();
    rows.push("not json\n".to_owned());
    rows.push("\n".to_owned());
    rows.push("{\"id\": \"X-1\"}\n".to_owned());
    let out = run(&tree("pc-junk", NOTES_TEXT, &rows));
    refused(&out, &format!("{LEDGER}:4: not one JSON object"));
    assert!(out.stderr.contains(&format!(
        "{LEDGER}:6: a row whose id (\"X-1\") is not of the series"
    )));
}

// Asserts REVIEWER_NOTE_NEVER_LOST.every_item_ledgered.
#[test]
fn a_bad_status_and_missing_fields_are_refused() {
    let rows = vec![
        row("RN-001", "\"status\": \"DONE\", "),
        row("RN-002", "\"status\": \"COVERED\", "),
        "{\"id\": \"RN-003\", \"source\": \"docs/gone.md\", \"status\": \"DECLINED\", \"returns\": [{\"date\": \"2026-12-06\"}]}\n".to_owned(),
    ];
    let out = run(&tree("pc-fields", NOTES_TEXT, &rows));
    for says in [
        "RN-001's status \"DONE\" is not UNCOVERED, COVERED or DECLINED",
        "RN-002 is COVERED with no by",
        "RN-002 is COVERED with no extent",
        "RN-003 has no anchor",
        "RN-003 is DECLINED with no reason",
        "RN-003's return 1 has no date or no reason",
        "RN-003's source docs/gone.md does not exist",
    ] {
        refused(&out, says);
    }
    let rows = vec![
        row("RN-001", "\"status\": \"COVERED\", \"by\": [\"lower_case\", \"ONE\", \"BUILDER_4\", \"MEASURED_MAX_BUILDERS\"], \"extent\": \"fully\", "),
        format!("{{\"id\": \"RN-002\", \"source\": \"{NOTES}\", \"anchor\": \"a\", \"status\": \"DECLINED\", \"reason\": \"not ours\", \"returns\": 3}}\n"),
        plain()[2].clone(),
    ];
    let out = run(&tree("pc-idents", NOTES_TEXT, &rows));
    refused(
        &out,
        "RN-001 is COVERED by \"lower_case\", not an ident's form",
    );
    assert!(
        out.stderr.contains("by \"ONE\"")
            && out.stderr.contains("by \"BUILDER_4\"")
            && !out.stderr.contains("by \"MEASURED_MAX_BUILDERS\"")
    );
    assert!(out.stderr.contains("RN-002's returns is not a list"));
}

// RN-001 split into RN-004 and RN-005, each quoting a concern of its passage; `parent` the passage's status and fields.
fn split(parent: &str, four: &str, five: &str) -> Vec<String> {
    vec![
        row("RN-001", &format!("{parent}\"split_into\": [\"RN-004\", \"RN-005\"], ")),
        plain()[1].clone(),
        plain()[2].clone(),
        format!("{{\"id\": \"RN-004\", \"source\": \"{NOTES}\", \"anchor\": \"First concern: builders wait on the gate.\", \"split_from\": \"RN-001\", {four}}}\n"),
        format!("{{\"id\": \"RN-005\", \"source\": \"{NOTES}\", \"anchor\": \"Second concern: reviews repeat themselves.\", \"split_from\": \"RN-001\", {five}}}\n"),
    ]
}

const COVERED: &str =
    "\"status\": \"COVERED\", \"by\": [\"GATE_WAIT_BOUND\"], \"extent\": \"fully\", ";
const UNC: &str = "\"status\": \"UNCOVERED\", \"returns\": []";
const COV_CHILD: &str = "\"status\": \"COVERED\", \"by\": [\"GATE_WAIT_BOUND\"], \"extent\": \"fully\", \"returns\": []";
const RULING: &str = "{\"id\": \"CR-001\", \"item\": \"RN-001\", \"idents\": [\"GATE_WAIT_BOUND\"], \"ruling\": \"PARTIAL\", \"why\": \"two concerns\", \"concerns\": [\"First concern: builders wait on the gate.\", \"Second concern: reviews repeat themselves.\"], \"date\": \"2026-12-06\", \"commit\": \"abc\"}\n";

// A committed base with `base` as its ledger, then `now` as the ledger on top.
fn ratcheted(tag: &str, base: &[String], now: &[String], rulings: Option<&str>) -> Outcome {
    let root = tree(tag, NOTES_TEXT, base);
    commit(&root);
    based(&root);
    put(&root, LEDGER, &ledger(now));
    if let Some(r) = rulings {
        put(&root, RULINGS, r);
    }
    run(&root)
}

// Asserts REVIEWER_NOTE_NEVER_LOST.every_item_ledgered.
#[test]
fn a_split_s_rows_name_each_other_and_quote_their_passage() {
    let out = run(&tree("pc-split-one", NOTES_TEXT, &[row("RN-001", "\"status\": \"UNCOVERED\", \"split_into\": [\"RN-004\"], "), plain()[1].clone(), plain()[2].clone(), format!("{{\"id\": \"RN-004\", \"source\": \"{NOTES}\", \"anchor\": \"First concern: builders wait on the gate.\", \"split_from\": \"RN-001\", {UNC}}}\n")]));
    refused(
        &out,
        "RN-001's split_into names 1 row(s) - a split names two children or more",
    );
    let mut rows = split("\"status\": \"UNCOVERED\", ", UNC, UNC);
    rows[0] = rows[0].replace("\"RN-005\"]", "\"RN-005\", \"RN-006\", \"RN-002\"]");
    rows[4] = rows[4]
        .replace("themselves", "nothing")
        .replace(NOTES, "docs/x.md");
    rows.push(format!("{{\"id\": \"RN-007\", \"source\": \"{NOTES}\", \"anchor\": \"x\", \"split_from\": \"RN-009\", {UNC}}}\n"));
    rows.push(format!("{{\"id\": \"RN-008\", \"source\": \"{NOTES}\", \"anchor\": \"x\", \"split_from\": \"RN-002\", {UNC}}}\n"));
    let out = run(&tree("pc-split-bad", NOTES_TEXT, &rows));
    for says in [
        "RN-001's split_into names RN-006, which has no row",
        "RN-001's split_into names RN-002, whose split_from does not name it back",
        "RN-005's source is not its passage RN-001's",
        "RN-005's anchor does not stand in the words of RN-001",
        "RN-007's split_from names RN-009, which has no row",
        "RN-008's split_from names RN-002, whose split_into does not list it",
    ] {
        refused(&out, says);
    }
}

// Asserts REVIEWER_NOTE_NEVER_LOST.every_item_ledgered.
#[test]
fn a_split_of_an_uncovered_passage_and_an_anchor_in_the_session_s_text_pass() {
    let mut rows = split("\"status\": \"UNCOVERED\", ", COV_CHILD, UNC);
    rows[4] = rows[4].replace(
        "Second concern: reviews repeat themselves.",
        "The session's note after it: measure the waits.",
    );
    let out = ratcheted("pc-split-unc", &plain(), &rows, None);
    assert_eq!(out.code, 0, "{}", out.stderr);
    assert!(out.stdout.contains("4 items (3 in the notes, 1 kept elsewhere), 3 UNCOVERED, 1 COVERED, 0 DECLINED; 0 returns; 1 UNCOVERED split children"));
}

// A child split again quotes its passage's passage, and a row with no `returns` field reads as none.
// Asserts REVIEWER_NOTE_NEVER_LOST.every_item_ledgered.
#[test]
fn a_split_child_split_again_quotes_the_first_passage() {
    let mut rows = split(
        "\"status\": \"UNCOVERED\", ",
        &format!("\"split_into\": [\"RN-006\", \"RN-007\"], {UNC}"),
        UNC,
    );
    rows.push(format!("{{\"id\": \"RN-006\", \"source\": \"{NOTES}\", \"anchor\": \"builders wait\", \"split_from\": \"RN-004\", {UNC}}}\n"));
    rows.push(format!("{{\"id\": \"RN-007\", \"source\": \"{NOTES}\", \"anchor\": \"on the gate.\", \"split_from\": \"RN-004\", \"status\": \"UNCOVERED\"}}\n"));
    let out = run(&tree("pc-split-twice", NOTES_TEXT, &rows));
    assert_eq!(out.code, 0, "{}", out.stderr);
    rows[6] = rows[6].replace("on the gate.", "off the gate.");
    let out = run(&tree("pc-split-twice-bad", NOTES_TEXT, &rows));
    refused(
        &out,
        "RN-007's anchor does not stand in the words of RN-004",
    );
}

// Asserts REVIEWER_NOTE_NEVER_LOST.every_item_ledgered.
#[test]
fn a_split_of_a_section_or_a_passage_kept_elsewhere_quotes_its_words() {
    let mut rows = plain();
    rows[1] = row(
        "RN-002",
        "\"status\": \"UNCOVERED\", \"split_into\": [\"RN-004\", \"RN-005\"], ",
    );
    rows[2] = rows[2].replace(
        "\"status\"",
        "\"split_into\": [\"RN-006\", \"RN-007\"], \"status\"",
    );
    for (id, from, src, anchor) in [
        ("RN-004", "RN-002", NOTES, "What the session found"),
        ("RN-005", "RN-002", NOTES, "A section with no block."),
        ("RN-006", "RN-003", "docs/x.md", "the reviewer should"),
        ("RN-007", "RN-003", "docs/x.md", "judge x"),
    ] {
        rows.push(format!("{{\"id\": \"{id}\", \"source\": \"{src}\", \"anchor\": \"{anchor}\", \"split_from\": \"{from}\", {UNC}}}\n"));
    }
    let out = run(&tree("pc-split-sec", NOTES_TEXT, &rows));
    assert_eq!(out.code, 0, "{}", out.stderr);
}

// Asserts REVIEWER_NOTE_NEVER_LOST.coverage_lost_with_reason.
#[test]
fn a_covered_passage_split_into_an_uncovered_child_needs_its_ruling_or_a_return() {
    let base = vec![
        row("RN-001", COVERED),
        plain()[1].clone(),
        plain()[2].clone(),
    ];
    // no ruling and no return: refused
    let out = ratcheted("pc-cov-bare", &base, &split(COVERED, COV_CHILD, UNC), None);
    refused(&out, "RN-005 is an UNCOVERED split child of RN-001, which was COVERED at the base, with no reason on record");
    // a ruling that holds: passes
    let ruled = split(
        &format!("{COVERED}\"split_ruling\": \"CR-001\", "),
        COV_CHILD,
        UNC,
    );
    let out = ratcheted("pc-cov-ruled", &base, &ruled, Some(RULING));
    assert_eq!(out.code, 0, "{}", out.stderr);
    // no ruling but a return on the UNCOVERED child: passes
    let returned = split(COVERED, COV_CHILD, "\"status\": \"UNCOVERED\", \"returns\": [{\"date\": \"2026-12-06\", \"reason\": \"half of it was never spoken to\"}]");
    let out = ratcheted("pc-cov-return", &base, &returned, None);
    assert_eq!(out.code, 0, "{}", out.stderr);
    assert!(out
        .stdout
        .contains("; 1 returns; 1 UNCOVERED split children"));
}

// Asserts REVIEWER_NOTE_NEVER_LOST.coverage_lost_with_reason.
#[test]
fn a_split_ruling_that_is_no_partial_of_the_passage_or_lacks_a_child_s_anchor_is_refused() {
    let base = vec![
        row("RN-001", COVERED),
        plain()[1].clone(),
        plain()[2].clone(),
    ];
    let ruled = split(
        &format!("{COVERED}\"split_ruling\": \"CR-001\", "),
        COV_CHILD,
        UNC,
    );
    for (tag, ruling, says) in [
        (
            "pc-r-none",
            None,
            "its split_ruling \"CR-001\" names no line of",
        ),
        (
            "pc-r-item",
            Some(RULING.replace("\"item\": \"RN-001\"", "\"item\": \"RN-002\"")),
            "its split_ruling CR-001 is not a PARTIAL ruling of RN-001",
        ),
        (
            "pc-r-kind",
            Some(RULING.replace("PARTIAL", "MISSED")),
            "its split_ruling CR-001 is not a PARTIAL ruling of RN-001",
        ),
        (
            "pc-r-anchor",
            Some(RULING.replace(
                "\"Second concern: reviews repeat themselves.\"",
                "\"something else\"",
            )),
            "its split_ruling CR-001 holds no concern quoting the anchor of RN-005",
        ),
        // a PARTIAL of one concern carries `concerns` empty, which backs no split
        (
            "pc-r-one",
            Some(RULING.replace(
                "[\"First concern: builders wait on the gate.\", \"Second concern: reviews repeat themselves.\"]",
                "[]",
            )),
            "its split_ruling CR-001 holds no concern quoting the anchor of RN-004, RN-005",
        ),
    ] {
        let out = ratcheted(tag, &base, &ruled, ruling.as_deref());
        refused(&out, says);
        let named = out.stderr.contains("RN-005 is an UNCOVERED split child");
        assert!(named, "{tag}");
    }
}

// Asserts REVIEWER_NOTE_NEVER_LOST.coverage_lost_with_reason.
#[test]
fn an_item_losing_its_coverage_needs_a_recorded_return() {
    let base = vec![
        row("RN-001", COVERED),
        row("RN-002", "\"status\": \"DECLINED\", \"reason\": \"r\", "),
        plain()[2].clone(),
    ];
    let out = ratcheted("pc-ret-bare", &base, &plain(), None);
    refused(
        &out,
        "RN-001 was COVERED at the base and is UNCOVERED with no new return",
    );
    assert!(out.stderr.contains("RN-002 was DECLINED at the base"));
    let now = vec![
        "{\"id\": \"RN-001\", \"source\": \"docs/process/reviewer-notes.md\", \"anchor\": \"a\", \"status\": \"UNCOVERED\", \"returns\": [{\"date\": \"2026-12-06\", \"reason\": \"its ident was retired\"}]}\n".to_owned(),
        row("RN-002", "\"status\": \"COVERED\", \"by\": [\"GATE_WAIT_BOUND\"], \"extent\": \"partly\", "),
        plain()[2].clone(),
        "{\"id\": \"RN-004\", \"source\": \"docs/x.md\", \"anchor\": \"judge x\", \"status\": \"UNCOVERED\", \"returns\": []}\n".to_owned(),
    ];
    let out = ratcheted("pc-ret-ok", &base, &now, None);
    assert_eq!(out.code, 0, "{}", out.stderr);
    assert!(out.stdout.contains(
        "4 items (2 in the notes, 2 kept elsewhere), 3 UNCOVERED, 1 COVERED, 0 DECLINED; 1 returns"
    ));
}

// Asserts REVIEWER_NOTE_NEVER_LOST.row_never_removed.
// Asserts REVIEWER_NOTE_NEVER_LOST.every_item_ledgered.
#[test]
fn a_removed_row_a_removed_return_and_a_new_row_not_uncovered_are_refused() {
    let base = vec![
        "{\"id\": \"RN-001\", \"source\": \"docs/process/reviewer-notes.md\", \"anchor\": \"a\", \"status\": \"UNCOVERED\", \"returns\": [{\"date\": \"2026-12-06\", \"reason\": \"r\"}]}\n".to_owned(),
        plain()[1].clone(),
        plain()[2].clone(),
    ];
    let now = vec![row("RN-001", "\"status\": \"UNCOVERED\", "), plain()[1].clone(), "{\"id\": \"RN-004\", \"source\": \"docs/x.md\", \"anchor\": \"x\", \"status\": \"DECLINED\", \"reason\": \"r\", \"returns\": []}\n".to_owned()];
    let out = ratcheted("pc-removed", &base, &now, None);
    refused(&out, "RN-003 was a row at the base and is gone");
    assert!(out
        .stderr
        .contains("RN-001 had 1 returns at the base and has 0"));
    assert!(out
        .stderr
        .contains("RN-004 is new since the base and DECLINED"));
    assert!(out.stderr.contains("3 problem(s); 3 items"));
}

#[test]
fn a_tree_with_neither_file_has_nothing_to_check_and_a_bad_argument_is_usage() {
    let root = held("pc-empty");
    let out = run(&root);
    assert_eq!(out.code, 0);
    assert!(out.stdout.contains("nothing to check"));
    assert_eq!(cli(&["--x".to_owned()]).code, 2);
    assert_eq!(cli(&["a".to_owned(), "b".to_owned()]).code, 2);
}

// Both files deleted while the base's ledger has rows: each base row is reported gone, never "nothing to check".
// Asserts REVIEWER_NOTE_NEVER_LOST.row_never_removed.
#[test]
fn deleting_the_notes_and_the_ledger_with_rows_at_the_base_reports_every_row_gone() {
    let none = |_: &str| None;
    let absent = |_: &str| false;
    let tree = Tree {
        read: &none,
        exists: &absent,
    };
    let v = judge(&tree, Some(&ledger(&plain())));
    assert_eq!(v.problems.len(), 3, "{:?}", v.problems);
    // `judge` never asks `exists` with no ledger row to read; asked here so that some test reaches the stand-in's line, which
    // coverage counts.
    assert!(!absent("docs/process/reviewer-notes.md"));
    for id in ["RN-001", "RN-002", "RN-003"] {
        let gone = format!("{id} was a row at the base and is gone");
        let found = v.problems.iter().any(|p| p.contains(&gone));
        assert!(found, "{id}");
    }
    assert!(judge(&tree, None).summary.contains("nothing to check"));
    assert!(judge(&tree, Some("")).problems.is_empty());
    let root = held("pc-deleted");
    put(&root, LEDGER, &ledger(&plain()));
    commit(&root);
    based(&root);
    std::fs::remove_file(root.join(LEDGER)).unwrap();
    refused(&run(&root), "RN-003 was a row at the base and is gone");
}

// What `make file-staged` hands in: a tree read through closures, and the base ledger as text.
// Asserts REVIEWER_NOTE_NEVER_LOST.asked_at_filing.
#[test]
fn the_judgment_reads_any_tree_it_is_handed() {
    let read = |p: &str| match p {
        NOTES => Some(NOTES_TEXT.to_owned()),
        LEDGER => Some(ledger(&plain()[..2])),
        _ => None,
    };
    let exists = |p: &str| p == "docs/x.md";
    let mut moved = plain();
    moved[2] = moved[2].replace("docs/x.md", "docs/y.md");
    let v = judge(
        &Tree {
            read: &|p: &str| (p == LEDGER).then(|| ledger(&moved)).or_else(|| read(p)),
            exists: &exists,
        },
        None,
    );
    assert_eq!(v.problems.len(), 1, "{:?}", v.problems);
    assert!(v.problems[0].contains("RN-003's source docs/y.md does not exist"));
    let v = judge(
        &Tree {
            read: &read,
            exists: &exists,
        },
        Some(&ledger(&plain())),
    );
    assert_eq!(v.problems.len(), 1);
    assert!(v.problems[0].contains("RN-003 was a row at the base and is gone"));
    assert!(v.summary.starts_with("2 items"));
}

// The GM's words moved to another file: the block of RN-001 left as a pointer line, and its words in a part of a dated rulings file.
const MOVED_TO: &str = "specs/open/features/503-x/rulings-2026-11-27/part-1.md";
const MOVED: &str = "# Rulings, part 9\n\n## RN-001: His first message\n\nMoved here from the notes.\n\n<!-- SOURCE: GM NOTES -->\n> First concern: builders wait on the gate.\n> Second concern: reviews repeat\n> themselves.\n<!-- END SOURCE -->\n\n## RN-002: Another\n\n<!-- SOURCE: GM NOTES -->\n> First concern: not this one.\n<!-- END SOURCE -->\n";

fn pointed(notes: &str) -> String {
    notes.replace(
        "<!-- SOURCE: GM NOTES -->\n> First concern: builders wait on the gate.\n> Second concern: reviews repeat\n> themselves.\n<!-- END SOURCE -->",
        "The GM's words: `specs/open/features/503-x/rulings-2026-11-27/part-1.md`, \"RN-001: His first message\", from \"First concern: builders\".",
    )
}

// Asserts REVIEWER_NOTE_NEVER_LOST.every_item_ledgered.
// Asserts GM_ATTRIBUTION_NAMES_HIS_WORDS.note_pointer_followed.
#[test]
fn a_pointer_to_the_gms_words_is_read_as_the_block_it_points_to() {
    let notes = pointed(NOTES_TEXT);
    assert_ne!(notes, NOTES_TEXT);
    let rows = split("\"status\": \"UNCOVERED\", ", UNC, UNC);
    let root = tree("pc-pointer", &notes, &rows);
    put(&root, MOVED_TO, MOVED);
    let out = run(&root);
    assert_eq!(out.code, 0, "{}", out.stderr);
    assert!(
        out.stdout.contains("(3 in the notes, 1 kept elsewhere)"),
        "{}",
        out.stdout
    );
    // in a feature's file named by its number, an item kept there too
    put(&root, "specs/open/features/498-x/request.md", MOVED);
    put(&root, NOTES, &notes.replace(MOVED_TO, "F498/request.md"));
    let kept = |file: &str| ledger(&rows).replace("docs/x.md", file);
    put(&root, LEDGER, &kept("F498/request.md"));
    let out = run(&root);
    assert_eq!(out.code, 0, "{}", out.stderr);
    put(&root, LEDGER, &kept("F498/gone.md"));
    refused(&run(&root), "source F498/gone.md does not exist");
    put(&root, NOTES, &notes);
    // a child's anchor is looked for in the words where they now stand, not in the pointer line
    let mut bad = rows.clone();
    bad[4] = bad[4].replace("reviews repeat", "reviews rerun");
    put(&root, LEDGER, &ledger(&bad));
    refused(
        &run(&root),
        "RN-005's anchor does not stand in the words of RN-001",
    );
}

// Asserts REVIEWER_NOTE_NEVER_LOST.every_item_ledgered.
// Asserts GM_ATTRIBUTION_NAMES_HIS_WORDS.note_pointer_followed.
#[test]
fn a_pointer_that_finds_no_words_is_refused_with_its_fix() {
    let root = tree("pc-pointer-none", &pointed(NOTES_TEXT), &plain());
    let says = |out: &Outcome, why: &str| {
        refused(
            out,
            &format!("{NOTES}:10: the GM's words this line points to are not found: {why}"),
        );
    };
    says(&run(&root), &format!("{MOVED_TO} cannot be read"));
    put(
        &root,
        MOVED_TO,
        &MOVED.replace("## RN-001: His first message", "## RN-001: Moved"),
    );
    says(
        &run(&root),
        &format!("{MOVED_TO} has no heading \"RN-001: His first message\""),
    );
    put(
        &root,
        MOVED_TO,
        &MOVED.replace("> First concern: builders", "> Concern: builders"),
    );
    says(
        &run(&root),
        &format!("{MOVED_TO}, \"RN-001: His first message\", holds no line with \"First concern: builders\""),
    );
}

// A line after an id line that opens as a pointer and does not parse is refused by its malformed part and the line's form, never by
// the id line, which stands where it should. A pointer that only lacks its closing period is such a line.
// Asserts REVIEWER_NOTE_NEVER_LOST.every_item_ledgered.
// Asserts GM_ATTRIBUTION_NAMES_HIS_WORDS.note_pointer_followed.
#[test]
fn a_malformed_pointer_is_refused_by_its_part_and_not_by_its_id_line() {
    let good = pointed(NOTES_TEXT);
    for (tag, from, to, why) in [
        (
            "pc-ptr-period",
            "builders\".",
            "builders\"",
            "does not end with a quote and a period",
        ),
        (
            "pc-ptr-tick",
            "words: `specs",
            "words: specs",
            "no backtick opens the file's path",
        ),
    ] {
        let notes = good.replace(from, to);
        assert_ne!(notes, good);
        let root = tree(tag, &notes, &plain());
        put(&root, MOVED_TO, MOVED);
        let out = run(&root);
        refused(&out, &format!("{NOTES}:10: the line after RN-001's id line opens as a pointer to the GM's words but does not parse: "));
        refused(&out, why);
        refused(&out, "write it as The GM's words: `<path from the root, or F498/request.md>`, \"<the heading's text>\", from \"<the words' opening>\".");
        refused(&out, "1 problem(s)");
    }
}

// In a section holding nothing else, its id line right after the heading, the same line passed as the section's own text.
// Asserts REVIEWER_NOTE_NEVER_LOST.every_item_ledgered.
// Asserts GM_ATTRIBUTION_NAMES_HIS_WORDS.note_pointer_followed.
#[test]
fn a_malformed_pointer_under_a_heading_s_id_line_is_refused() {
    let notes = NOTES_TEXT.replace(
        "<!-- item: RN-002 -->\n\n",
        "<!-- item: RN-002 -->\nThe GM's words: `docs/x.md`, \"H\", from \"w\"\n\n",
    );
    let out = run(&tree("pc-ptr-section", &notes, &plain()));
    refused(
        &out,
        &format!("{NOTES}:20: the line after RN-002's id line opens as a pointer"),
    );
    refused(&out, "1 problem(s)");
}

// Prose that opens the same way away from an id line is the session's text.
// Asserts GM_ATTRIBUTION_NAMES_HIS_WORDS.note_pointer_followed.
#[test]
fn a_line_opening_as_a_pointer_away_from_an_id_line_is_text() {
    let notes = NOTES_TEXT.replace(
        "The session's note after it",
        "The GM's words: as above. The session's note after it",
    );
    let out = run(&tree("pc-ptr-prose", &notes, &plain()));
    assert_eq!(out.code, 0, "{}", out.stderr);
}
