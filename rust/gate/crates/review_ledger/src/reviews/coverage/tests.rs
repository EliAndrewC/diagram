// The note-mark check's bundle and record, on fixtures.

use std::path::Path;

use serde_json::Value;

use super::super::tests::{dir, put, sh};
use super::*;

const NOTES_TEXT: &str = "# Notes\n\nHeader text.\n\n## First message\n<!-- item: RN-001 -->\n<!-- SOURCE: GM NOTES -->\n> First words of the GM.\n<!-- END SOURCE -->\n\nSession text after the first block.\n\n<!-- item: RN-002 -->\n<!-- SOURCE: GM NOTES -->\n> Second block words.\n<!-- END SOURCE -->\n\nSession note after second.\n\n## A section with no block\n<!-- item: RN-003 -->\nSession prose of the section.\n\n### Third message\nSession text before the block.\n<!-- item: RN-004 -->\n<!-- SOURCE: GM NOTES -->\n> Fourth words.\n>\n> Fifth words.\n<!-- END SOURCE -->\nTrailing session text.\n";

const LEDGER_TEXT: &str = concat!(
    "{\"id\": \"RN-001\", \"source\": \"docs/process/reviewer-notes.md\", \"anchor\": \"a\"}\n",
    "{\"id\": \"RN-002\", \"source\": \"docs/process/reviewer-notes.md\", \"anchor\": \"b\"}\n",
    "\n",
    "{\"id\": \"RN-003\", \"source\": \"docs/process/reviewer-notes.md\", \"anchor\": \"c\"}\n",
    "{\"id\": \"RN-004\", \"source\": \"docs/process/reviewer-notes.md\", \"anchor\": \"d\"}\n",
);

// RN-001 and RN-004 addressed, by a rule, a list's question, a tool and a decision that is not there; RN-002 in part; RN-003 waiting.
const MARKS: &str = concat!(
    "{\"note\": \"RN-001\", \"state\": \"full\", \"evidence\": [\"COUNT_IS_MEASURED.count_measured\", \"checks.md#5\"], \"by\": \"t\", \"utc\": \"2026-12-25T20:00:00Z\"}\n",
    "{\"note\": \"RN-002\", \"state\": \"partly\", \"evidence\": [\"checks.md#5\"], \"left\": \"the other half\", \"by\": \"t\", \"utc\": \"2026-12-25T20:00:00Z\"}\n",
    "{\"note\": \"RN-003\", \"state\": \"waits\", \"on\": \"reviewer\", \"by\": \"t\", \"utc\": \"2026-12-25T20:00:00Z\"}\n",
    "{\"note\": \"RN-004\", \"state\": \"unmeasured\", \"figure\": \"none known\", \"evidence\": [\"COUNT_IS_MEASURED\", \"rust/tool.rs\", \"TOKEN_COST_FIRST.cheapest\"], \"by\": \"t\", \"utc\": \"2026-12-25T21:00:00Z\"}\n",
);

fn store() -> Store {
    Store::of(MARKS)
}

// A tree holding the notes, the ledger and one ident's directory (`TOKEN_COST_FIRST` has none).
fn world(name: &str) -> karo_os::tempdir::Held<std::path::PathBuf> {
    let d = dir(name);
    put(&d, NOTES, NOTES_TEXT);
    put(&d, LEDGER, LEDGER_TEXT);
    put(
        &d,
        "docs/process/COUNT_IS_MEASURED/CLAUDE.md",
        "- `count_measured`: the count is measured.\n",
    );
    put(
        &d,
        "docs/process/question-lists/checks.md",
        "# Checks\n\n## 5. Does it see every case?\n\nThe whole list.\n",
    );
    put(&d, "rust/tool.rs", "// The tool, whole.\n");
    put(
        &d,
        "docs/process/COUNT_IS_MEASURED/why.md",
        "The builder count is measured.\n",
    );
    put(
        &d,
        "docs/process/COUNT_IS_MEASURED/data/run.json",
        "{\"n\": 4}\n",
    );
    put(
        &d,
        "docs/process/COUNT_IS_MEASURED/refs.json",
        "{\"citations\": [\"a citing file\"]}\n",
    );
    put(
        &d,
        "docs/process/COUNT_IS_MEASURED/measurements/2026-11-25/unit/results.md",
        "A measured unit's long figures.\n",
    );
    put(
        &d,
        "docs/process/COUNT_IS_MEASURED/measurements/2026-12-01/other/run.log",
        "Another unit.\n",
    );
    d
}

fn row(id: &str, source: &str, anchor: &str) -> Row {
    Row {
        id: id.to_owned(),
        source: source.to_owned(),
        anchor: anchor.to_owned(),
    }
}

// A reader that finds no file: the notes' own blocks need none, and a pointer read by it is not found
// ([`a_pointer_that_finds_no_words_says_why`]).
fn unread(_: &str) -> Option<String> {
    None
}

fn words(id: &str) -> String {
    words::of_notes(NOTES_TEXT, id, &unread).text.unwrap()
}

#[test]
fn a_passage_holds_its_block_and_the_session_text_after_it_to_the_next_item() {
    assert_eq!(
        words("RN-001"),
        "<!-- SOURCE: GM NOTES -->\n> First words of the GM.\n<!-- END SOURCE -->\n\nSession text after the first block."
    );
    // the second passage of a section begins at its own id line, not at the heading
    assert_eq!(
        words("RN-002"),
        "<!-- SOURCE: GM NOTES -->\n> Second block words.\n<!-- END SOURCE -->\n\nSession note after second."
    );
    let under = words::of_notes(NOTES_TEXT, "RN-002", &unread).under;
    assert_eq!(under.as_deref(), Some("## First message"));
}

#[test]
fn a_sections_first_passage_takes_the_session_text_before_its_block() {
    assert_eq!(
        words("RN-004"),
        "Session text before the block.\n<!-- SOURCE: GM NOTES -->\n> Fourth words.\n>\n> Fifth words.\n<!-- END SOURCE -->\nTrailing session text."
    );
}

#[test]
fn a_section_item_is_its_heading_to_the_next_heading() {
    assert_eq!(
        words("RN-003"),
        "## A section with no block\nSession prose of the section."
    );
}

#[test]
fn an_id_the_notes_do_not_hold_has_no_words() {
    let w = words::of_notes(NOTES_TEXT, "RN-999", &unread);
    assert_eq!(w.under, None);
    assert!(w.text.unwrap_err().contains("RN-999"));
    // a passage before any heading starts at the file's top
    let w = words::of_notes(
        "<!-- item: RN-001 -->\n<!-- SOURCE: GM NOTES -->\n> x\n",
        "RN-001",
        &unread,
    );
    assert_eq!(w.text.unwrap(), "<!-- SOURCE: GM NOTES -->\n> x");
}

#[test]
fn an_item_outside_the_notes_is_read_by_its_anchor() {
    let d = dir("cov-outside");
    put(&d, "a.md", "# Title\n\nintro\n\n## Why\nfirst para line\nsecond para line\n\nnext para\n\n### Sub\nsub text\n\n## Out of scope\nnot this\n");
    put(
        &d,
        "r.jsonl",
        "{\"q\": \"one\"}\n{\"q\": \"Start the run now\"}\n",
    );
    put(
        &d,
        "specs/open/features/498-x/r.md",
        "# T\n\n## Why\nhis words\n",
    );
    let of = |source: &str, anchor: &str| words::of_source(&d, &row("RN-200", source, anchor)).text;
    // a feature's file named by its number
    assert_eq!(of("F498/r.md", "Why").unwrap(), "## Why\nhis words");
    assert_eq!(
        of("a.md", "line 7: \"second para ...\"").unwrap(),
        "first para line\nsecond para line"
    );
    assert_eq!(
        of("a.md", "line 5: \"## Why\"").unwrap(),
        "## Why\nfirst para line\nsecond para line"
    );
    assert_eq!(
        of("r.jsonl", "line 2: \"x\"").unwrap(),
        "{\"q\": \"Start the run now\"}"
    );
    assert_eq!(
        of("a.md", "Why").unwrap(),
        "## Why\nfirst para line\nsecond para line\n\nnext para\n\n### Sub\nsub text"
    );
    assert_eq!(
        of("a.md", "Why - \"his words\"").unwrap().lines().next(),
        Some("## Why")
    );
    assert_eq!(of("a.md", "\"next para ...\"").unwrap(), "next para");
    assert_eq!(
        of("r.jsonl", "\"Start the run now ...\"").unwrap(),
        "{\"q\": \"Start the run now\"}"
    );
    assert!(of("a.md", "line 99: \"x\"")
        .unwrap_err()
        .contains("no line 99"));
    assert!(of("a.md", "line x: \"x\"")
        .unwrap_err()
        .contains("no line x"));
    assert!(of("a.md", "\"nowhere at all\"")
        .unwrap_err()
        .contains("not found"));
    assert!(of("a.md", "\"\"").unwrap_err().contains("empty"));
    assert!(of("gone.md", "Why").unwrap_err().contains("cannot be read"));
}

#[test]
fn a_notes_row_is_read_by_its_id_line_and_another_by_its_source() {
    let d = world("cov-row");
    let notes = row("RN-003", NOTES, "ignored");
    assert!(words_of(&d, NOTES_TEXT, &notes)
        .text
        .unwrap()
        .starts_with("## A section"));
    let out = row("RN-301", "missing.md", "Why");
    assert!(words_of(&d, NOTES_TEXT, &out).text.is_err());
}

#[test]
fn the_ledger_is_read_row_by_row_and_a_bad_line_named() {
    let got = rows(LEDGER_TEXT).unwrap();
    assert_eq!(got.len(), 4);
    assert_eq!(got[3], row("RN-004", NOTES, "d"));
    assert_eq!(
        rows("{}\n[1]\n").unwrap_err(),
        format!("{LEDGER} line 2 is no JSON object")
    );
}

// Asserts REVIEWER_NOTE_NEVER_LOST.coverage_judged_when_asked.
#[test]
fn the_addressed_notes_are_chosen_and_a_named_one_must_rest_on_something() {
    let all = rows(LEDGER_TEXT).unwrap();
    let ids = |v: &[Item]| v.iter().map(|i| i.row.id.clone()).collect::<Vec<_>>();
    let named = |list: &[&str]| {
        let list: Vec<String> = list.iter().map(|s| (*s).to_owned()).collect();
        chosen(&all, &store(), Some(&list))
    };
    assert_eq!(
        ids(&chosen(&all, &store(), None).unwrap()),
        ["RN-001", "RN-004"]
    );
    // one marked in part is judged where it is named, once
    assert_eq!(ids(&named(&["RN-002", "RN-002"]).unwrap()), ["RN-002"]);
    assert!(named(&["RN-003"])
        .unwrap_err()
        .contains("no mark that names evidence"));
    assert!(named(&["RN-777"]).unwrap_err().contains("no row"));
}

// Asserts REVIEWER_NOTE_NEVER_LOST.coverage_judged_when_asked, REVIEWER_NOTE_NEVER_LOST.measurement_units_named.
#[test]
fn two_notes_are_bundled_with_what_their_marks_rest_on() {
    let d = world("cov-bundle");
    let out = d.join("out");
    let said = bundle(&d, &store(), None, &out, "abc123").unwrap();
    assert!(said.contains("2 item(s) in 1 bundle(s)"), "{said}");
    let md_path = out.join("bundle-01.md");
    assert!(said.contains(&format!("Agent(subagent_type: \"note-mark-check\", prompt: \"Read the bundle {} and rule each item in it.\")", md_path.display())));
    let md = std::fs::read_to_string(&md_path).unwrap();
    assert!(md.contains(&format!(
        "BUNDLE: {}\nTREE: abc123\nITEMS: RN-001 RN-004\n",
        md_path.display()
    )));
    assert!(md.contains("## ITEM RN-001") && md.contains("## ITEM RN-004"));
    // a passage's words hold the session's text after its block
    assert!(md.contains("> First words of the GM.\n<!-- END SOURCE -->\n\nSession text after the first block.\n````"));
    assert!(md.contains("UNDER: ### Third message"));
    // what each rests on, once whichever note names it: a decision, a list and a tool whole; what is not there is said
    assert!(md.contains("MARKED: unmeasured\nBY: COUNT_IS_MEASURED rust/tool.rs TOKEN_COST_FIRST.cheapest\nFIGURE, as marked: none known\n"));
    assert_eq!(md.matches("\n## COUNT_IS_MEASURED\n").count(), 1);
    assert!(
        md.contains("### docs/process/question-lists/checks.md\n\n````text\n# Checks")
            && md.contains("The whole list.")
    );
    assert!(md.contains("### rust/tool.rs\n\n````text\n// The tool, whole."));
    assert_eq!(md.matches("The builder count is measured.").count(), 1);
    assert!(md.contains("### docs/process/COUNT_IS_MEASURED/data/run.json"));
    // the ident's generated list of citations is named, not bundled
    assert!(!md.contains("a citing file"));
    assert!(md.contains("## COUNT_IS_MEASURED\n\nCITATIONS NOT BUNDLED: docs/process/COUNT_IS_MEASURED/refs.json, the generated list of the files that cite the decision; named, not given.\nMEASUREMENTS NOT BUNDLED: "));
    // the ident's measurement units are named, not bundled whole
    assert!(!md.contains("A measured unit's long figures."));
    assert!(!md.contains("### docs/process/COUNT_IS_MEASURED/measurements/"));
    assert!(md.contains("MEASUREMENTS NOT BUNDLED: docs/process/COUNT_IS_MEASURED/measurements/ holds 2 file(s) in 2 unit(s) (2026-11-25/unit, 2026-12-01/other); named, not given: the decision and its measurements.jsonl stand for them.\n"));
    assert!(md.contains("## TOKEN_COST_FIRST\n\nNOT FOUND: TOKEN_COST_FIRST.cheapest: no decision docs/process/TOKEN_COST_FIRST/"));
    let data: Value =
        serde_json::from_str(&std::fs::read_to_string(out.join("bundle-01.json")).unwrap())
            .unwrap();
    assert_eq!(data["commit"], "abc123");
    assert_eq!(data["items"][1]["id"], "RN-004");
    assert_eq!(data["items"][1]["mark"], "2026-12-25T21:00:00Z");
    assert_eq!(data["items"][1]["evidence"][1], "rust/tool.rs");
}

// The notes are a head and its parts, `reviewer-notes/part-<n>.md`: an item's words are read from the part that holds it.
#[test]
fn an_item_in_a_part_of_the_notes_is_bundled_with_its_words() {
    let d = world("cov-parts");
    let (head, rest) = NOTES_TEXT.split_once("### Third message").unwrap();
    put(&d, NOTES, head);
    put(
        &d,
        "docs/process/reviewer-notes/part-1.md",
        &format!("# Notes - part 1 of 1\n\n### Third message{rest}"),
    );
    let out = d.join("out");
    bundle(&d, &store(), None, &out, "c").unwrap();
    let md = std::fs::read_to_string(out.join("bundle-01.md")).unwrap();
    assert!(md.contains("> Fourth words.\n>\n> Fifth words."), "{md}");
    assert!(md.contains("UNDER: ### Third message"), "{md}");
}

// Catches a part's last item running on into the next part: its words end with its part, whether it is a passage or a section, and the
// text a part opens with goes to that part's first item, without the part's title.
#[test]
fn an_items_words_end_with_its_part() {
    let d = dir("cov-part-end");
    let block = |id: &str, words: &str| {
        format!("<!-- item: {id} -->\n<!-- SOURCE: GM NOTES -->\n> {words}\n<!-- END SOURCE -->\n")
    };
    put(
        &d,
        NOTES,
        &format!("# Notes\n\n### A message\n\n{}", block("RN-001", "One.")),
    );
    put(
        &d,
        "docs/process/reviewer-notes/part-1.md",
        &format!(
            "# Notes, part 1\n\nA lead-in:\n\n{}\nText after.\n\n### A section\n<!-- item: RN-003 -->\nThe section's text.\n",
            block("RN-002", "Two.")
        ),
    );
    put(
        &d,
        "docs/process/reviewer-notes/part-2.md",
        &format!("# Notes, part 2\n\n{}", block("RN-004", "Four.")),
    );
    let notes = notes_text(&d);
    let of = |id: &str| words::of_notes(&notes, id, &unread);
    let passage =
        |words: &str| format!("<!-- SOURCE: GM NOTES -->\n> {words}\n<!-- END SOURCE -->");
    assert_eq!(of("RN-001").text.unwrap(), passage("One."));
    let second = of("RN-002");
    assert_eq!(second.under.as_deref(), Some("### A message"));
    assert_eq!(
        second.text.unwrap(),
        format!("A lead-in:\n\n{}\n\nText after.", passage("Two."))
    );
    assert_eq!(
        of("RN-003").text.unwrap(),
        "### A section\nThe section's text."
    );
    assert_eq!(of("RN-004").text.unwrap(), passage("Four."));
}

// Asserts REVIEWER_NOTE_NEVER_LOST.coverage_judged_when_asked.
#[test]
fn items_past_a_bundles_size_go_to_the_next_bundle() {
    let d = world("cov-many");
    let ids = 1..=BUNDLE_ITEMS + 1;
    let line = |i: usize| {
        format!(
            "{{\"id\": \"RN-{i:03}\", \"source\": \"x.md\", \"anchor\": \"line 1: \\\"x\\\"\"}}\n"
        )
    };
    let mark = |i: usize| {
        format!(
            "{{\"note\": \"RN-{i:03}\", \"state\": \"full\", \"evidence\": [\"rust/tool.rs\"]}}\n"
        )
    };
    put(&d, LEDGER, &ids.clone().map(line).collect::<String>());
    let store = Store::of(&ids.map(mark).collect::<String>());
    let out = d.join("out");
    let said = bundle(&d, &store, None, &out, "c").unwrap();
    assert!(said.contains("in 2 bundle(s)"), "{said}");
    let second = std::fs::read_to_string(out.join("bundle-02.md")).unwrap();
    assert!(second.contains(&"bundle 2 of 2\n".to_string()));
    assert!(second.contains("NO WORDS FOUND: x.md cannot be read"));
    assert!(second.contains("ANCHOR: line 1: \"x\""));
}

#[test]
fn nothing_addressed_bundles_nothing_and_a_bad_world_is_named() {
    let d = dir("cov-none");
    let run = |store: &Store, out: &str| bundle(&d, store, None, &d.join(out), "c");
    assert!(run(&store(), "o").unwrap_err().contains("cannot be read"));
    put(&d, LEDGER, LEDGER_TEXT);
    assert_eq!(
        run(&Store::default(), "o").unwrap(),
        format!("coverage-bundle: no note of {LEDGER} is marked full or unmeasured - nothing to bundle\n")
    );
    put(&d, "blocker", "a file");
    assert!(run(&store(), "blocker/o")
        .unwrap_err()
        .contains("cannot be made"));
}

#[test]
fn a_fence_outruns_the_backticks_inside() {
    assert_eq!(fenced("plain"), "````text\nplain\n````\n");
    assert_eq!(fenced("a `````` b"), "```````text\na `````` b\n```````\n");
}

// The bundle of the world's two items, made, and its Markdown's path.
fn bundled(d: &Path) -> std::path::PathBuf {
    bundle(d, &store(), None, &d.join("out"), "abc123").unwrap();
    d.join("out/bundle-01.md")
}

fn reply(md: &Path, body: &str) -> String {
    format!("Some preamble.\n\nBUNDLE: {}\n\n{body}", md.display())
}

const GOOD: &str = "ITEM RN-001\nRULING: CAPTURED\nWHY: \"First words\" is spoken to by \"measured\".\n\n**ITEM RN-004**\nRULING: PARTIAL\nWHY: the count is spoken to;\nthe token cost is not.\nLEFT: the token cost\nof each builder\n\nThat is all.\n";

fn rulings(d: &Path) -> Vec<Value> {
    Store::read(d).rulings
}

// Asserts REVIEWER_NOTE_NEVER_LOST.coverage_judged_when_asked.
#[test]
fn each_ruling_is_a_line_of_the_marks_store_naming_the_mark_it_judged() {
    let d = world("cov-record");
    let md = bundled(&d);
    let said = record::record(&d, &reply(&md, GOOD)).unwrap();
    assert!(
        said.contains("2 ruling(s) recorded") && said.contains("1 CAPTURED, 1 PARTIAL, 0 MISSED")
    );
    let got = rulings(&d);
    assert_eq!(
        (&got[0]["note"], &got[0]["ruling"]),
        (&json!("RN-001"), &json!("CAPTURED"))
    );
    assert!(got[0].get("left").is_none());
    assert_eq!(
        got[1]["why"],
        "the count is spoken to; the token cost is not."
    );
    assert_eq!(got[1]["left"], "the token cost of each builder");
    assert_eq!(got[1]["mark"], "2026-12-25T21:00:00Z");
    assert_eq!(got[1]["evidence"][1], "rust/tool.rs");
    assert_eq!(
        (&got[1]["commit"], &got[1]["by"]),
        (&json!("abc123"), &json!(AGENT))
    );
    // a second reply is added after the first
    let again = "ITEM RN-001\nRULING: MISSED\nWHY: nothing names it.\nITEM RN-004\nRULING: CAPTURED\nWHY: w\n";
    record::record(&d, &reply(&md, again)).unwrap();
    assert_eq!(rulings(&d).len(), 4);
    assert_eq!(rulings(&d)[2]["ruling"], "MISSED");
}

// Asserts REVIEWER_NOTE_NEVER_LOST.coverage_judged_when_asked.
#[test]
fn a_bad_reply_is_refused_whole_and_nothing_written() {
    let d = world("cov-refuse");
    let md = bundled(&d);
    let four = "ITEM RN-004\nRULING: MISSED\nWHY: w\n";
    let one = "ITEM RN-001\nRULING: CAPTURED\nWHY: w\n";
    let cases = [
        (
            format!("ITEM RN-001\nRULING: SPOKEN\nWHY: w\n{four}"),
            "RN-001: `SPOKEN` is no ruling",
        ),
        (
            format!("{one}ITEM RN-004\nRULING: PARTIAL\nWHY: w\n"),
            "RN-004: a PARTIAL says LEFT",
        ),
        (
            format!("{one}LEFT: some\n{four}"),
            "RN-001: LEFT belongs to a PARTIAL alone, not to CAPTURED",
        ),
        (one.to_owned(), "no ruling for RN-004"),
        (
            format!("{one}{four}ITEM RN-009\nRULING: MISSED\nWHY: w\n"),
            "RN-009 is not an item of",
        ),
        (format!("{one}{one}{four}"), "RN-001 is ruled twice"),
        (
            format!("ITEM RN-001\nRULING: CAPTURED\n{four}"),
            "RN-001: no WHY",
        ),
        (
            format!("ITEM RN-001\nWHY: w\n{four}"),
            "RN-001: `` is no ruling",
        ),
        (
            format!("RULING: CAPTURED\n{one}{four}"),
            "`RULING: CAPTURED` stands before any ITEM line",
        ),
    ];
    for (body, want) in cases {
        let got = record::record(&d, &reply(&md, &body)).unwrap_err();
        assert!(got.contains(want), "{want}\n{got}");
    }
    assert!(record::record(&d, GOOD)
        .unwrap_err()
        .contains("no `BUNDLE: <path>` line"));
    let gone = reply(&d.join("out/bundle-09.md"), GOOD);
    assert!(record::record(&d, &gone)
        .unwrap_err()
        .contains("bundle-09.json cannot be read"));
    put(&d, "out/bundle-08.json", "[]\n");
    let bad = reply(&d.join("out/bundle-08.md"), GOOD);
    assert!(record::record(&d, &bad)
        .unwrap_err()
        .contains("bundle-08.json is no bundle's record"));
    assert!(rulings(&d).is_empty());
    // a store that cannot be written refuses; a bundle that cannot be written too
    std::fs::create_dir_all(super::super::note_marks::path(&d)).unwrap();
    assert!(record::record(&d, &reply(&md, GOOD))
        .unwrap_err()
        .contains("cannot be written"));
    let e = world("cov-unwritable");
    std::fs::create_dir_all(e.join("out/bundle-01.md")).unwrap();
    assert!(bundle(&e, &store(), None, &e.join("out"), "c")
        .unwrap_err()
        .contains("bundle-01.md cannot be written"));
}

// Asserts REVIEWER_NOTE_NEVER_LOST.coverage_judged_when_asked.
#[test]
fn the_commands_bundle_in_a_repository_and_record_a_saved_reply() {
    let d = world("cov-cli");
    std::fs::create_dir_all(d.join(".git")).unwrap();
    let bundle = |ids: &str| {
        let args = ["--ids".to_owned(), ids.to_owned()];
        bundle_by(&args, &d, &|| Some("c0".to_owned()))
    };
    put(&d, ".git/karo-note-marks/marks.jsonl", MARKS);
    let got = bundle("RN-001,RN-004");
    assert_eq!(got.code, 0, "{}", got.stderr);
    let md = got
        .stdout
        .lines()
        .find_map(|l| l.split("Read the bundle ").nth(1))
        .unwrap()
        .split(" and rule")
        .next()
        .unwrap()
        .to_owned();
    assert!(md.contains("/karo-coverage/"), "{md}");
    let text = std::fs::read_to_string(&md).unwrap();
    assert!(text.contains("TREE: c0\n"), "{text}");
    put(&d, "reply.txt", &reply(Path::new(&md), GOOD));
    let rec = checked_cli(&[d.join("reply.txt").display().to_string()], &d);
    assert_eq!(rec.code, 0, "{}", rec.stderr);
    assert_eq!(rulings(&d.join(".git")).len(), 2);
    assert_eq!(bundle("RN-003").code, 1);
    assert_eq!(checked_cli(&[], &d).code, 2);
    let missing = checked_cli(&[d.join("none.txt").display().to_string()], &d);
    assert!(missing.stderr.contains("none.txt cannot be read"));
    let outside = dir("cov-cli-outside");
    for got in [
        bundle_cli(&[], &outside),
        checked_cli(&["r".to_owned()], &outside),
    ] {
        assert!(got.stderr.contains("is in no git repository"), "{got:?}");
    }
}

#[test]
fn a_repository_with_no_commit_is_said_and_a_record_not_json_refused() {
    let d = world("cov-uncommitted");
    put(&d, ".git/karo-note-marks/marks.jsonl", MARKS);
    let got = bundle_by(&[], &d, &|| None);
    let at = got.stdout.split("Read the bundle ").nth(1).unwrap();
    let text = std::fs::read_to_string(at.split(" and rule").next().unwrap()).unwrap();
    assert!(text.contains("TREE: uncommitted\n"), "{text}");
    put(&d, "out/bundle-07.json", "not json\n");
    let bad = reply(&d.join("out/bundle-07.md"), GOOD);
    assert!(record::record(&d, &bad).unwrap_err().contains("expected"));
}

// The GM's words kept in another file: RN-001's block in the notes is a pointer line, its words stand in a part of a dated rulings
// file, and they are read there for the bundle as the block they were.
const MOVED: &str = "# Rulings, part 9\n\n## RN-001: First message\n\nMoved here from the notes.\n\n<!-- SOURCE: GM NOTES -->\n> First words of the GM.\n<!-- END SOURCE -->\n\n## RN-002: Another\n\n<!-- SOURCE: GM NOTES -->\n> First words, but not these.\n<!-- END SOURCE -->\n";

fn pointed() -> String {
    NOTES_TEXT.replace(
        "<!-- SOURCE: GM NOTES -->\n> First words of the GM.\n<!-- END SOURCE -->",
        "The GM's words: `specs/open/features/503-x/rulings-2026-11-27/part-1.md`, \"RN-001: First message\", from \"First words\".",
    )
}

// Asserts GM_ATTRIBUTION_NAMES_HIS_WORDS.note_pointer_followed.
#[test]
fn a_pointer_to_the_gms_words_is_read_as_the_block_it_points_to() {
    let d = dir("cov-pointer");
    put(
        &d,
        "specs/open/features/503-x/rulings-2026-11-27/part-1.md",
        MOVED,
    );
    let notes = pointed();
    let of = |id: &str| words_of(&d, &notes, &row(id, NOTES, "a"));
    assert_eq!(of("RN-001").text.unwrap(), words("RN-001"));
    assert_eq!(of("RN-001").under.as_deref(), Some("## First message"));
    assert_eq!(of("RN-002").text.unwrap(), words("RN-002"));
    // the same words in a feature's file, named by its number
    put(&d, "specs/open/features/498-x/request.md", MOVED);
    let notes = notes.replace(
        "specs/open/features/503-x/rulings-2026-11-27/part-1.md",
        "F498/request.md",
    );
    let got = words_of(&d, &notes, &row("RN-001", NOTES, "a"));
    assert_eq!(got.text.unwrap(), words("RN-001"));
}

// Asserts GM_ATTRIBUTION_NAMES_HIS_WORDS.note_pointer_followed.
#[test]
fn a_pointer_that_finds_no_words_says_why() {
    let d = dir("cov-pointer-none");
    let notes = pointed();
    let why = || {
        words_of(&d, &notes, &row("RN-001", NOTES, "a"))
            .text
            .unwrap_err()
    };
    assert_eq!(
        why(),
        "the GM's words RN-001 points to are not found: specs/open/features/503-x/rulings-2026-11-27/part-1.md cannot be read"
    );
    // the notes read alone, by a reader that finds no file, say the same
    let alone = words::of_notes(&notes, "RN-001", &unread).text.unwrap_err();
    assert_eq!(alone, why());
}

// The tests kept on the real program, each saying why no value stands in for it.
mod e2e {
    use super::*;

    // on real `git`: the tree's commit, and a commit given as evidence by its message and its files
    #[test]
    fn a_bundle_names_the_trees_commit_and_shows_one_given_as_evidence() {
        let d = world("cov-commit");
        sh(
            &d,
            "git init -q . && git add docs && git -c user.email=a@b -c user.name=a commit -qm 'the message'",
        );
        let id = super::super::super::git(&d, &["rev-parse", "HEAD"]).unwrap();
        let mark =
            format!("{{\"note\": \"RN-001\", \"state\": \"full\", \"evidence\": [\"{id}\"]}}\n");
        put(&d, ".git/karo-note-marks/marks.jsonl", &mark);
        let got = bundle_cli(&["--ids".to_owned(), "RN-001".to_owned()], &d);
        let at = got.stdout.split("Read the bundle ").nth(1).unwrap();
        let text = std::fs::read_to_string(at.split(" and rule").next().unwrap()).unwrap();
        assert!(text.contains(&format!("TREE: {id}\n")), "{text}");
        assert!(text.contains(&format!("### commit {id}, its message")),);
        assert!(
            text.contains("\nthe message\n") && text.contains("A\tdocs/process/coverage.jsonl"),
        );
    }
}
