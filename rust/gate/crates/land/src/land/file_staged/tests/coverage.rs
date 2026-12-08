//! 479 T03: a filing of the process reviewer notes or their ledger asks `check process-coverage` of what it would put on `staging` -
//! a note with no id, a source that is not filed, or coverage lost with no return stops it, `staging` unmoved; a whole one files.

use l7r_gate_core::ci::fixtures::{git, put};

use super::super::super::branches::STAGING;
use super::super::file;
use super::{World, STAGED};

const NOTES: &str = "docs/process/reviewer-notes.md";
const LEDGER: &str = "docs/process/coverage.jsonl";
const WHOLE: &str = "# Notes\n\n## His first message\n\n<!-- item: RN-001 -->\n<!-- SOURCE: GM NOTES -->\n> words\n<!-- END SOURCE -->\n";

fn row(id: &str, source: &str, status: &str) -> String {
    format!("{{\"id\": \"{id}\", \"source\": \"{source}\", \"anchor\": \"a\", {status}, \"returns\": []}}\n")
}

#[test]
fn a_filing_of_the_notes_or_the_ledger_is_checked_and_a_refusal_stops_it() {
    let w = World::new("file-staged-coverage", STAGED);
    put(&w.root, NOTES, WHOLE);
    let covered = "\"status\": \"COVERED\", \"by\": [\"GATE_WAIT_BOUND\"], \"extent\": \"fully\"";
    put(&w.root, LEDGER, &row("RN-001", NOTES, covered));
    let said = file(
        &w.root,
        "479: the notes",
        &[NOTES.to_owned(), LEDGER.to_owned()],
        None,
    );
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert_eq!(
        git(&w.root, &["rev-parse", STAGING]),
        git(&w.root, &["rev-parse", "HEAD"])
    );
    // a note appended with no id, and a row whose source the filing does not hold
    let tip = git(&w.root, &["rev-parse", STAGING]);
    put(&w.root, NOTES, &format!("{WHOLE}\n## His second message\n\n<!-- SOURCE: GM NOTES -->\n> more\n<!-- END SOURCE -->\n"));
    put(
        &w.root,
        LEDGER,
        &format!(
            "{}{}",
            row("RN-001", NOTES, covered),
            row("RN-002", "docs/unfiled.md", "\"status\": \"UNCOVERED\"")
        ),
    );
    let said = file(&w.root, "479: a second note", &[], None);
    assert_eq!(said.code, 1, "{}", said.stdout);
    let err = said.stderr;
    assert!(
        err.contains("file-staged: STOPPED - refs/heads/staging unmoved"),
        "{err}"
    );
    assert!(
        err.contains(&format!(
            "  {NOTES}:12: a GM block has no id line before it - write <!-- item: RN-003 -->"
        )),
        "{err}"
    );
    assert!(
        err.contains("RN-002's source docs/unfiled.md does not exist"),
        "{err}"
    );
    assert_eq!(git(&w.root, &["rev-parse", STAGING]), tip);
    // the ratchet against staging's tip: RN-001 back to UNCOVERED with no return
    put(&w.root, NOTES, WHOLE);
    put(
        &w.root,
        LEDGER,
        &row("RN-001", NOTES, "\"status\": \"UNCOVERED\""),
    );
    let said = file(&w.root, "479: coverage lost", &[], None);
    assert_eq!(said.code, 1, "{}", said.stdout);
    assert!(
        said.stderr
            .contains("RN-001 was COVERED at the base and is UNCOVERED with no new return"),
        "{}",
        said.stderr
    );
    // with its return, and a source the filing holds (a directory too): filed
    put(&w.root, "docs/kept/x.md", "x\n");
    let back = "{\"id\": \"RN-001\", \"source\": \"docs/process/reviewer-notes.md\", \"anchor\": \"a\", \"status\": \"UNCOVERED\", \"returns\": [{\"date\": \"2026-12-07\", \"reason\": \"its ident retired\"}]}\n";
    put(
        &w.root,
        LEDGER,
        &format!(
            "{back}{}",
            row("RN-002", "docs/kept", "\"status\": \"UNCOVERED\"")
        ),
    );
    let said = file(
        &w.root,
        "479: coverage returned",
        &["docs/kept/x.md".to_owned()],
        None,
    );
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert_eq!(
        git(&w.root, &["rev-parse", STAGING]),
        git(&w.root, &["rev-parse", "HEAD"])
    );
}

/// 484 T34: the notes split into a head and `reviewer-notes/part-<n>.md`: a filing that changes a part alone is the session's own
/// file and is checked - a note appended there with no id stops it.
#[test]
fn a_filing_of_a_part_of_the_notes_is_checked() {
    let w = World::new("file-staged-coverage-part", STAGED);
    let part = "docs/process/reviewer-notes/part-1.md";
    put(&w.root, NOTES, "# Notes\n");
    put(&w.root, part, WHOLE);
    let covered = "\"status\": \"COVERED\", \"by\": [\"GATE_WAIT_BOUND\"], \"extent\": \"fully\"";
    put(&w.root, LEDGER, &row("RN-001", NOTES, covered));
    let said = file(
        &w.root,
        "484: the notes in parts",
        &[NOTES.to_owned(), part.to_owned(), LEDGER.to_owned()],
        None,
    );
    assert_eq!(said.code, 0, "{}", said.stderr);
    let tip = git(&w.root, &["rev-parse", STAGING]);
    put(&w.root, part, &format!("{WHOLE}\n## His second message\n\n<!-- SOURCE: GM NOTES -->\n> more\n<!-- END SOURCE -->\n"));
    let said = file(&w.root, "484: a note in a part", &[], None);
    assert_eq!(said.code, 1, "{}", said.stdout);
    assert!(
        said.stderr
            .contains(&format!("  {part}:12: a GM block has no id line before it")),
        "{}",
        said.stderr
    );
    assert_eq!(git(&w.root, &["rev-parse", STAGING]), tip);
}
