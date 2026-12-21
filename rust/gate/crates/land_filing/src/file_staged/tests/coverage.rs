// 479 T03: a filing of the process reviewer notes or their ledger asks `check process-coverage` of what it would put on `staging` -
// a note with no id, a source that is not filed, or coverage lost with no return stops it, `staging` unmoved; a whole one files.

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

// 484 T34: the notes split into a head and `reviewer-notes/part-<n>.md`: a filing that changes a part alone is the session's own
// file and is checked - a note appended there with no id stops it.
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

// 477 T415, RED FIRST on check-2409's and check-2411's shape: a note whose pointer reaches a feature directory the filing holds
// back (485's request.md, its spec unreviewed) was judged on the merged commit, which holds the directory, and filed onto a
// `staging` that did not - the batch gate red on the dangling pointer, ejected twice (repair r471). The notes and the ledger are
// held back with the directory, the rest filed, and the next filing, its spec FAITHFUL, files both.
#[test]
fn a_note_pointing_into_a_held_back_directory_is_held_back_with_it() {
    let w = World::new("file-staged-coverage-held", STAGED);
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
    // a new feature's request.md (no spec: held), a note pointing into it, its row, and a task filed beside them
    let request = "specs/490-p/request.md";
    put(
        &w.root,
        request,
        "# Request\n\n## The GM on nesting (2026-12-12)\n\n<!-- SOURCE: GM NOTES -->\n> Also, I keep seeing the snag.\n<!-- END SOURCE -->\n",
    );
    let noted = format!("{WHOLE}\n## His second message\n\n<!-- item: RN-002 -->\nThe GM's words: `{request}`, \"The GM on nesting (2026-12-12)\", from \"Also, I keep seeing\".\n");
    put(&w.root, NOTES, &noted);
    let rows = format!(
        "{}{}",
        row("RN-001", NOTES, covered),
        row("RN-002", NOTES, "\"status\": \"UNCOVERED\"")
    );
    put(&w.root, LEDGER, &rows);
    put(&w.root, super::TASKS_MD, &super::with_task("T10"));
    let said = file(
        &w.root,
        "485: its request and the note",
        &[request.to_owned()],
        None,
    );
    assert_eq!(said.code, 0, "{}", said.stderr);
    let on = |rel: &str| git(&w.root, &["show", &format!("{STAGING}:{rel}")]);
    assert!(on(super::TASKS_MD).contains("T10 filed"));
    assert!(!on(NOTES).contains("RN-002"), "{}", on(NOTES));
    assert!(!on(LEDGER).contains("RN-002"), "{}", on(LEDGER));
    assert!(
        said.stdout.contains(&format!(
            "{LEDGER}, {NOTES} (a note or ledger row points into specs/490-p, held back"
        )),
        "{}",
        said.stdout
    );
    // its spec FAITHFUL: the directory, the note and its row filed together
    put(&w.root, "specs/490-p/spec.md", super::FAITHFUL_SPEC);
    let said = file(
        &w.root,
        "485: its spec",
        &["specs/490-p/spec.md".to_owned()],
        None,
    );
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert!(!said.stdout.contains("held back"), "{}", said.stdout);
    assert!(on(NOTES).contains("RN-002"));
    assert!(on(LEDGER).contains("RN-002"));
}

// 477 T415's plan review: the commit `staging` takes with the notes held back is judged again - there the tip's own notes stand,
// and one of them may point at a file the filing removes, which stops the filing, `staging` unmoved. And where the notes, ledger
// and directory are all the filing holds, nothing new is filed.
#[test]
fn the_commit_with_the_notes_held_back_is_judged_again() {
    let w = World::new("file-staged-coverage-held-again", STAGED);
    let old = "docs/old.md";
    let words = "# Old\n\n## Words\n\n<!-- SOURCE: GM NOTES -->\n> Also, the old words.\n<!-- END SOURCE -->\n";
    put(&w.root, old, words);
    let pointed = format!("# Notes\n\n## His first message\n\n<!-- item: RN-001 -->\nThe GM's words: `{old}`, \"Words\", from \"Also, the old words\".\n");
    put(&w.root, NOTES, &pointed);
    let covered = "\"status\": \"COVERED\", \"by\": [\"GATE_WAIT_BOUND\"], \"extent\": \"fully\"";
    put(&w.root, LEDGER, &row("RN-001", NOTES, covered));
    let said = file(
        &w.root,
        "479: the notes",
        &[NOTES.to_owned(), LEDGER.to_owned(), old.to_owned()],
        None,
    );
    assert_eq!(said.code, 0, "{}", said.stderr);
    let tip = git(&w.root, &["rev-parse", STAGING]);
    // the old file removed, RN-001's words written in, and RN-002 pointing into a held directory
    let request = "specs/490-p/request.md";
    put(
        &w.root,
        request,
        "# Request\n\n## The GM on nesting (2026-12-12)\n\n<!-- SOURCE: GM NOTES -->\n> Also, I keep seeing the snag.\n<!-- END SOURCE -->\n",
    );
    git(&w.root, &["rm", "-q", old]);
    git(&w.root, &["commit", "-qm", "the old file removed"]);
    let noted = format!("{WHOLE}\n## His second message\n\n<!-- item: RN-002 -->\nThe GM's words: `{request}`, \"The GM on nesting (2026-12-12)\", from \"Also, I keep seeing\".\n");
    put(&w.root, NOTES, &noted);
    let rows = format!(
        "{}{}",
        row("RN-001", NOTES, covered),
        row("RN-002", NOTES, "\"status\": \"UNCOVERED\"")
    );
    put(&w.root, LEDGER, &rows);
    let said = file(&w.root, "485: the note", &[request.to_owned()], None);
    assert_eq!(said.code, 1, "{}", said.stdout);
    assert!(
        said.stderr.contains(&format!(
            "{NOTES}:6: the GM's words this line points to are not found: {old} cannot be read"
        )),
        "{}",
        said.stderr
    );
    assert_eq!(git(&w.root, &["rev-parse", STAGING]), tip);
    // the old file back: the directory, the note and nothing else - nothing new filed
    put(&w.root, old, words);
    let said = file(&w.root, "485: the old file back", &[old.to_owned()], None);
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert!(said.stdout.contains("nothing new"), "{}", said.stdout);
    assert_eq!(git(&w.root, &["rev-parse", STAGING]), tip);
}

// 501 T26: a notes part the filing changes is asked to merge with itself as itself by the carry's rule by item - one holding an
// id twice stops the filing, `staging` unmoved, naming the part; another path is never asked, and a part with its own ending (a
// trailing blank line, part-18.md's shape) files.
#[test]
fn a_notes_part_the_carry_would_not_keep_as_it_stands_stops_the_filing() {
    const PART: &str = "docs/process/reviewer-notes/part-1.md";
    let w = World::new("file-staged-notes-part", STAGED);
    let note = |n: &str| {
        format!(
            "<!-- item: RN-{n} -->\n<!-- SOURCE: GM NOTES -->\n> words {n}\n<!-- END SOURCE -->\n"
        )
    };
    let whole = format!("# Notes, part 1\n\n{}\n\n", note("001"));
    put(&w.root, PART, &whole);
    put(
        &w.root,
        LEDGER,
        &row("RN-001", NOTES, "\"status\": \"UNCOVERED\""),
    );
    let said = file(
        &w.root,
        "501: a part",
        &[PART.to_owned(), LEDGER.to_owned()],
        None,
    );
    assert_eq!(said.code, 0, "{}{}", said.stdout, said.stderr);
    let tip = git(&w.root, &["rev-parse", STAGING]);
    put(&w.root, PART, &format!("{whole}{}", note("001")));
    let said = file(&w.root, "501: RN-001 twice", &[], None);
    assert_eq!(said.code, 1, "{}", said.stdout);
    assert!(
        said.stderr.contains(&format!("{PART}: the carried commit's parent holds the item RN-001 twice - the carry's merge by item would not carry it as it stands")),
        "{}",
        said.stderr
    );
    assert_eq!(git(&w.root, &["rev-parse", STAGING]), tip);
}
