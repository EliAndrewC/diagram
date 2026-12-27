// A filing of the process reviewer notes or their ledger asks `check process-coverage` of what it would put on `staging`: a note with no
// id, a source that is not filed, or coverage lost with no return stops it, `staging` unmoved; a whole one files.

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

// A clone whose `staging` holds the ident the rows name.
fn world(tag: &str) -> World {
    let w = World::new(tag, STAGED);
    let ident = "docs/process/GATE_WAIT_BOUND";
    put(&w.root, &format!("{ident}/CLAUDE.md"), "the summary\n");
    put(&w.root, &format!("{ident}/why.md"), "why\n");
    put(&w.root, &format!("{ident}/ident.json"), "{}\n");
    git(&w.root, &["add", "-A"]);
    git(&w.root, &["commit", "-qm", "the ident"]);
    git(&w.root, &["update-ref", STAGING, "HEAD"]);
    w
}

// Asserts REVIEWER_NOTE_NEVER_LOST.asked_at_filing.
#[test]
fn a_filing_of_the_notes_or_the_ledger_is_checked_and_a_refusal_stops_it() {
    let w = world("file-staged-coverage");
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
    put(&w.root, "docs/records/kept/x.md", "x\n");
    let back = "{\"id\": \"RN-001\", \"source\": \"docs/process/reviewer-notes.md\", \"anchor\": \"a\", \"status\": \"UNCOVERED\", \"returns\": [{\"date\": \"2026-12-07\", \"reason\": \"its ident retired\"}]}\n";
    put(
        &w.root,
        LEDGER,
        &format!(
            "{back}{}",
            row("RN-002", "docs/records/kept", "\"status\": \"UNCOVERED\"")
        ),
    );
    let said = file(
        &w.root,
        "479: coverage returned",
        &["docs/records/kept/x.md".to_owned()],
        None,
    );
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert_eq!(
        git(&w.root, &["rev-parse", STAGING]),
        git(&w.root, &["rev-parse", "HEAD"])
    );
}

// The notes are a head and its `reviewer-notes/part-<n>.md`: a filing that changes a part alone is of the session's own file and is checked
// - a note appended there with no id stops it.
// Asserts REVIEWER_NOTE_NEVER_LOST.asked_at_filing.
#[test]
fn a_filing_of_a_part_of_the_notes_is_checked() {
    let w = world("file-staged-coverage-part");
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

// A note whose pointer reaches a feature directory the filing holds back (a request.md whose spec is unreviewed): the notes and the ledger
// are held back with the directory, the rest filed, and the next filing, its spec FAITHFUL, files both. Judged only on the merged commit,
// which holds the directory, the note would pass and then point at nothing on `staging`.
// Asserts REVIEWER_NOTE_NEVER_LOST.asked_at_filing.
#[test]
fn a_note_pointing_into_a_held_back_directory_is_held_back_with_it() {
    let w = world("file-staged-coverage-held");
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
    // a new feature's request.md (no spec: held), a note pointing into it by the feature's number, its row, and a task filed beside them
    let request = "specs/open/features/490-p/request.md";
    put(
        &w.root,
        request,
        "# Request\n\n## The GM on nesting (2026-12-12)\n\n<!-- SOURCE: GM NOTES -->\n> Also, I keep seeing the snag.\n<!-- END SOURCE -->\n",
    );
    let noted = format!("{WHOLE}\n## His second message\n\n<!-- item: RN-002 -->\nThe GM's words: `F490/request.md`, \"The GM on nesting (2026-12-12)\", from \"Also, I keep seeing\".\n");
    put(&w.root, NOTES, &noted);
    let rows = format!(
        "{}{}",
        row("RN-001", NOTES, covered),
        row("RN-002", NOTES, "\"status\": \"UNCOVERED\"")
    );
    put(&w.root, LEDGER, &rows);
    super::with_task(&w.root, "T10");
    let said = file(
        &w.root,
        "485: its request and the note",
        &[request.to_owned(), super::own("T10")[0].clone()],
        None,
    );
    assert_eq!(said.code, 0, "{}", said.stderr);
    let on = |rel: &str| git(&w.root, &["show", &format!("{STAGING}:{rel}")]);
    assert!(super::holds_task(&w.root, STAGING, "T10"));
    assert!(!on(NOTES).contains("RN-002"), "{}", on(NOTES));
    assert!(!on(LEDGER).contains("RN-002"), "{}", on(LEDGER));
    assert!(
        said.stdout.contains(&format!(
            "{LEDGER}, {NOTES} (a note or ledger row points into specs/open/features/490-p, held back"
        )),
        "{}",
        said.stdout
    );
    // its spec FAITHFUL: the directory, the note and its row filed together
    put(
        &w.root,
        "specs/open/features/490-p/spec.md",
        super::FAITHFUL_SPEC,
    );
    let said = file(
        &w.root,
        "485: its spec",
        &["specs/open/features/490-p/spec.md".to_owned()],
        None,
    );
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert!(!said.stdout.contains("held back"), "{}", said.stdout);
    assert!(on(NOTES).contains("RN-002"));
    assert!(on(LEDGER).contains("RN-002"));
}

// The commit `staging` takes with the notes held back is judged again: there the tip's own notes stand, and one of them may point at a file
// the filing removes, which stops the filing, `staging` unmoved. And where the notes, ledger and directory are all the filing holds,
// nothing new is filed.
// Asserts REVIEWER_NOTE_NEVER_LOST.asked_at_filing.
#[test]
fn the_commit_with_the_notes_held_back_is_judged_again() {
    let w = world("file-staged-coverage-held-again");
    let old = "docs/records/old.md";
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
    let request = "specs/open/features/490-p/request.md";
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

// A notes part the filing changes is merged with itself by the carry's rule, note by note, and must come out as it went in: one holding an
// id twice stops the filing, `staging` unmoved, naming the part; another path is never asked, and a part that ends in a blank line files.
// Asserts REVIEWER_NOTE_NEVER_LOST.asked_at_filing.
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

// The notes unchanged, a file one of them points at is edited: the quoted words gone from it stop the filing, and words that were gone
// before it stop no later one. A ledger row naming no ident stops one too, by the whole tree's checks. The note names
// the file by its path here, and by its feature's number in the next test.
// Asserts REVIEWER_NOTE_NEVER_LOST.asked_at_filing.
#[test]
fn a_file_a_note_points_at_edited_out_of_its_words_stops_the_filing() {
    edited_out(
        "file-staged-coverage-pointed",
        "specs/open/features/451-x/request.md",
    );
}

// Catches a note that names the file by its feature's number read as naming none.
// Asserts REVIEWER_NOTE_NEVER_LOST.asked_at_filing.
#[test]
fn a_file_a_note_names_by_its_feature_s_number_stops_the_filing_too() {
    edited_out("file-staged-coverage-numbered", "F451/request.md");
}

fn edited_out(tag: &str, pointer: &str) {
    let w = world(tag);
    let request = "specs/open/features/451-x/request.md";
    let words = "# Request\n\n## Words\n\n<!-- SOURCE: GM NOTES -->\n> Also, the old words.\n<!-- END SOURCE -->\n";
    put(&w.root, request, words);
    let pointed = format!("# Notes\n\n## His first message\n\n<!-- item: RN-001 -->\nThe GM's words: `{pointer}`, \"Words\", from \"Also, the old words\".\n");
    put(&w.root, NOTES, &pointed);
    let uncovered = row("RN-001", NOTES, "\"status\": \"UNCOVERED\"");
    put(&w.root, LEDGER, &uncovered);
    let new = [NOTES.to_owned(), LEDGER.to_owned(), request.to_owned()];
    let said = file(&w.root, "479: the notes", &new, None);
    assert_eq!(said.code, 0, "{}", said.stderr);
    let tip = git(&w.root, &["rev-parse", STAGING]);
    put(&w.root, request, &format!("{words}\nA line more.\n"));
    let said = file(&w.root, "451: a line more", &[], None);
    assert_eq!(said.code, 0, "{}", said.stderr);
    let more = git(&w.root, &["rev-parse", STAGING]);
    assert_ne!(more, tip);
    put(&w.root, request, &words.replace("the old words", "others"));
    let said = file(&w.root, "451: other words", &[], None);
    assert!(
        said.code == 1 && said.stderr.contains("check process-coverage refuses"),
        "{}",
        said.stderr
    );
    assert_eq!(git(&w.root, &["rev-parse", STAGING]), more);
    // stood before: what brings nothing passes
    let gone = git(&w.root, &["rev-parse", "HEAD"]);
    put(&w.root, request, "# Request\n\n## Words\n\nnone\n");
    git(&w.root, &["commit", "-qam", "none"]);
    let refused = super::super::coverage::refusals(&w.root, &gone, "HEAD").unwrap();
    assert_eq!(refused, [""; 0]);
    git(&w.root, &["checkout", "-q", "--detach", &more]);
    let named = "\"status\": \"COVERED\", \"by\": [\"NO_SUCH\"], \"extent\": \"fully\"";
    put(&w.root, LEDGER, &row("RN-001", NOTES, named));
    let said = file(&w.root, "479: a row", &[], None);
    let err = said.stderr;
    assert!(
        said.code == 1
            && err.contains("a check of the whole tree would refuse every batch")
            && err.contains("RN-001 is COVERED by NO_SUCH"),
        "{err}"
    );
    assert_eq!(git(&w.root, &["rev-parse", STAGING]), more);
}

// Catches a request named by its feature's number read as not there once the feature stands in a folder, and one that is not there passed.
// Asserts REVIEWER_NOTE_NEVER_LOST.asked_at_filing.
#[test]
fn a_row_s_source_is_found_by_its_feature_s_number() {
    let w = world("file-staged-coverage-number");
    let request = "specs/open/features/452-y/request.md";
    put(&w.root, request, "# His words\n\n<!-- item: RN-001 -->\n<!-- SOURCE: GM NOTES -->\n> words\n<!-- END SOURCE -->\n");
    git(&w.root, &["add", "-A"]);
    git(&w.root, &["commit", "-qm", "a request"]);
    let tip = w.rev("HEAD");
    let judged = |source: &str| {
        put(
            &w.root,
            LEDGER,
            &row("RN-001", source, "\"status\": \"UNCOVERED\""),
        );
        git(&w.root, &["add", "-A"]);
        git(&w.root, &["commit", "-qm", "a row"]);
        let said = super::super::coverage::judged(&w.root, &tip, &w.rev("HEAD")).unwrap();
        said.join("; ")
    };
    let gone = "F452/none.md";
    assert!(!judged("F452/request.md").contains("F452/request.md"));
    assert!(judged(gone).contains(gone));
}

// Catches a file edited as its feature moved taken for one that moved as it was, whose number is not looked for in the notes.
// Asserts REVIEWER_NOTE_NEVER_LOST.asked_at_filing.
#[test]
fn a_file_moved_as_it_was_is_no_edited_one() {
    let (open, closed) = ("specs/open/features/451-x", "specs/closed/features/451-x");
    let none = "0".repeat(40);
    let entry =
        |was: &str, now: &str, path: &str| format!(":100644 100644 {was} {now} M\0{path}\0");
    let raw = [
        entry("a", &none, &format!("{open}/plan.md")),
        entry("b", &none, &format!("{open}/request.md")),
        entry(&none, "a", &format!("{closed}/plan.md")),
        entry(&none, "c", &format!("{closed}/request.md")),
        entry("d", "e", "docs/a.md"),
    ];
    let (paths, edited) = super::super::coverage::changed(&raw.concat());
    assert_eq!(paths.len(), 5);
    let edited: Vec<String> = edited.into_iter().collect();
    let want = [
        "docs/a.md".to_owned(),
        format!("{closed}/request.md"),
        format!("{open}/request.md"),
    ];
    assert_eq!(edited, want);
}
