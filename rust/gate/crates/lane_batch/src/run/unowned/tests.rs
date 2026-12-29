// The paths a row names and their owners, and the batch's end on them, on a bare directory where no file has a filing. A review's first
// pass refused so is the snapshot crate's `snapshot/review/tests.rs`.

use super::*;
use crate::run::fixup::tests::{lane, of, phase, reds, row, strings};
use karo_gate_core::ci::fixtures::no_repo;
use karo_os::tempdir::TempDir;

const FILED: &str = "0123456789abcdef";

// A bare directory holding `files`.
fn holding(tag: &str, files: &[&str]) -> TempDir {
    let dir = no_repo(tag);
    for f in files {
        let at = dir.path().join(f);
        std::fs::create_dir_all(at.parent().unwrap()).unwrap();
        std::fs::write(at, "x\n").unwrap();
    }
    dir
}

// [`FILED`] the one commit that wrote what stands under `under`.
fn filed(under: &str) -> impl Fn(&str) -> String + '_ {
    move |p| {
        let line = p.starts_with(under).then(|| format!("{FILED}\tc\n"));
        line.unwrap_or_default()
    }
}

// Asserts FOREIGN_RED_EJECTS_NOTHING.named_file_ends_batch.
#[test]
fn a_row_names_the_files_of_its_tree_and_every_feature_s_spec_each_once_with_its_owner() {
    let dir = holding(
        "lane-unowned-paths",
        &["specs/open/features/470-c/spec.md", "map-data/m.py"],
    );
    let dir = dir.path();
    let wrote = filed("specs/open/features/470-c/");
    let row = "open-features: | specs/open/features/467-a/spec.md  (no spec.md - write one first) | \u{1b}[1mreview-gate FAILED: specs/open/features/470-c/spec.md\u{1b}[0m | /map-data/m.py, map-data/m.py again | docs/process/audits/<slug>.md | specs/*/tasks.md | rust/none.rs | specs/open/features/470-c/spec.md.";
    let files = paths(dir, row);
    assert_eq!(
        files,
        [
            "specs/open/features/467-a/spec.md",
            "specs/open/features/470-c/spec.md",
            "map-data/m.py"
        ]
    );
    assert_eq!(
        by_owner(&files, &[], &wrote),
        format!("feature 467-a's spec: specs/open/features/467-a/spec.md; the session's filing {} (\"c\"): specs/open/features/470-c/spec.md; main's own file: map-data/m.py", short(FILED))
    );
    assert!(paths(dir, "the clone's lock is held (pid 42)").is_empty());
    // two files of one owner: one group, each named in order
    let two = ["map-data/m.py".to_owned(), "map-data/n.py".to_owned()];
    assert_eq!(
        by_owner(&two, &[], &wrote),
        "main's own file: map-data/m.py, map-data/n.py"
    );
}

// Asserts FOREIGN_RED_EJECTS_NOTHING.tip_asked_before_batch.
#[test]
fn a_batch_waits_only_on_the_snapshot_it_froze_and_reads_frozen_from_its_batch_line_alone() {
    let lane = [
        json!({"event": "batch", "batch": "lane-1", "mode": "snapshot", "snapshot": "d1"}),
        json!({"event": "batch", "batch": "lane-2", "changes": []}),
        json!({"event": EVENT, "batch": "lane-1", "frozen": "d1"}),
    ];
    assert!(waits(&lane, "d1"));
    assert!(!waits(&lane, "d2"));
    assert_eq!(frozen(&lane, "lane-1").as_deref(), Some("d1"));
    assert_eq!(frozen(&lane, "lane-2"), None);
    assert_eq!(frozen(&lane, "lane-3"), None);
}

// Asserts FOREIGN_RED_EJECTS_NOTHING.named_file_ends_batch.
#[test]
fn a_closing_row_names_each_feature_its_reasons_name_by_its_spec_directory_and_no_other_row_does() {
    let files = [
        "specs/open/features/449-a/tasks.md",
        "specs/open/features/450-b/spec.md",
    ];
    let dir = holding("lane-unowned-closing-paths", &files);
    let dir = dir.path();
    let row = "push-checks: sync-with-main: REFUSED: a feature this push closes owes what closing owes (feature 375) - it said: 449-a owes its implementation check (feature 378): 0028 | 449-a owes its implementation check: 0229 | 375-gone has no report.md | 450-b's x is carried here and `k` is not in 450-b/measurements.json (FR-014)";
    assert_eq!(
        paths(dir, row),
        ["specs/open/features/449-a/", "specs/open/features/450-b/"]
    );
    assert_eq!(
        by_owner(
            &paths(dir, row)[..1],
            &[],
            &filed("specs/open/features/449-a/")
        ),
        format!(
            "the session's filing {} (\"c\"): specs/open/features/449-a/",
            short(FILED)
        )
    );
    assert!(paths(dir, "spec-lint: 449-a owes its implementation check").is_empty());
}

// Asserts FOREIGN_RED_EJECTS_NOTHING.named_file_ends_batch.
#[test]
fn a_spec_directory_s_owner_passes_over_the_batch_s_own_changes_to_the_filing_before_them() {
    // a change of the batch that writes under the closing feature's directory
    let change = "a0bc8d71e1".to_owned();
    let wrote = |_: &str| format!("{change}\t477 T36: noted\n{FILED}\tc\n");
    let paths = ["specs/open/features/449-a/".to_owned()];
    assert_eq!(
        by_owner(&paths, &[(change.clone(), "change")], &wrote),
        format!(
            "the session's filing {} (\"c\"): specs/open/features/449-a/",
            short(FILED)
        )
    );
    // every commit that wrote it the batch's: the feature's spec, never one of the batch's changes
    let all = [
        (change.clone(), "change"),
        (FILED.to_owned(), "review-only commit"),
    ];
    assert_eq!(
        by_owner(&paths, &all, &wrote),
        "feature 449-a's spec: specs/open/features/449-a/"
    );
    let lane = [
        json!({"event": "batch", "batch": "lane-1", "changes": ["a", "b"], "review_only": ["c"]}),
        json!({"event": "batch", "batch": "lane-1", "changes": ["z"]}),
    ];
    let own = |sha: &str, kind| (sha.to_owned(), kind);
    assert_eq!(
        of_batch(&lane, "lane-1"),
        [
            own("a", "change"),
            own("b", "change"),
            own("c", "review-only commit")
        ]
    );
    assert!(of_batch(&lane, "lane-2").is_empty());
}

const STALE: &str =
    "research/questions/0359-what-did-a-teapot-cost-in-edo-japan-plain-to-fine.originals.html";
const PART: &str = "specs/open/features/461-x/archive/refuse.md";

// A row on [`PART`], as the push checks print it.
const TAKEN: &str = "push-checks: /specs/open/features/461-x/archive/refuse.md:3: task id T01 is taken (030-T01-T01.md:3) - file a task with `make task-add F=<n> KIND=<kind>/<domain> TITLE=...`, which takes the next free id";

// The record gate's row of `owed` unit(s), `m` of them answered only at `develop`'s content, in the words of `owed`'s
// `at_develop::said`.
fn record_row(owed: usize, m: usize) -> String {
    format!(
        "entry-gate.sh: RECORD GATE: the delta owes record checks that have no answer at the content being pushed. | record-owed: {owed} unit(s) owed | {AT_DEVELOP}: {STALE} ({m} unit(s)) - the answer stands for content this tree does not hold | (+7 more line(s))"
    )
}

// Snapshot batch `id` of c1 and c2 formed over d1, its first pass refused on `text` whose stopping rows `stops` picks, each change
// writing `files`: its end line, none where said already, or the stop. `develop` stands at the snapshot.
fn ended(
    l: &Lane,
    id: &str,
    text: &str,
    stops: &dyn Fn(&str) -> bool,
    files: &[&str],
) -> Result<Option<String>, String> {
    ended_at(l, id, text, stops, files, None)
}

// A part of batch `id`'s bisection refused on `text`, every row stopping, `develop` at `tip` where past the snapshot.
fn part(l: &Lane, id: &str, text: &str, tip: Option<&str>) -> Result<Option<String>, String> {
    let n = (2, true);
    refused_at(l, id, n, text, &|_| true, &["a.txt"], tip)
}

// [`ended`], `develop` at `tip` where past the snapshot.
fn ended_at(
    l: &Lane,
    id: &str,
    text: &str,
    stops: &dyn Fn(&str) -> bool,
    files: &[&str],
    tip: Option<&str>,
) -> Result<Option<String>, String> {
    refused_at(l, id, (1, false), text, stops, files, tip)
}

// [`ended_at`] at attempt `n`, a bisection under way or not.
fn refused_at(
    l: &Lane,
    id: &str,
    n: (usize, bool),
    text: &str,
    stops: &dyn Fn(&str) -> bool,
    files: &[&str],
    tip: Option<&str>,
) -> Result<Option<String>, String> {
    let fields =
        json!({"batch": id, "mode": crate::lines::MODE, "snapshot": "d1", "changes": ["c1", "c2"]});
    l.append("batch", &fields).unwrap();
    let units: Vec<String> = attribute::reds(&[], ("", ""), &Place::read(l.common, &[]), text)
        .into_iter()
        .map(|r| r.unit)
        .filter(|u| stops(u))
        .collect();
    let each: Vec<(String, attribute::Change)> = ["c1", "c2"]
        .iter()
        .zip(files)
        .map(|(c, f)| {
            let files = vec![(*f).to_owned()];
            let tasks = Vec::new();
            ((*c).to_owned(), attribute::Change { files, tasks })
        })
        .collect();
    let reads = Reads {
        each: &each,
        written: &|_| String::new(),
        subject: &|_| "461 T01: one".to_owned(),
        past: &|_| Ok(tip.map(str::to_owned)),
    };
    match refused(l, (id, l.common), n, &units, (text, "at"), &reads)? {
        Some(Attempt::Unowned(line)) => Ok(line),
        other => {
            assert!(other.is_none(), "the refusal is not read as its rows'");
            Err(PART_RED.to_owned())
        }
    }
}

// What [`refused_at`] says of a split's part read as its red.
const PART_RED: &str = "the part's red";

// A bare directory holding the stale page, and a lane over it.
fn bare(tag: &str) -> TempDir {
    holding(tag, &[STALE, "a.txt", "docs/shared.md"])
}

// [`ended`]'s line for the first batch of a directory of its own refused on `rows`, every one stopping.
fn end_line(rows: &[&str]) -> String {
    let dir = bare("lane-unowned-line");
    let text = row(&rows.join("\n  "));
    let l = lane(dir.path());
    let line = ended(&l, "lane-1", &text, &|_| true, &[]).unwrap().unwrap();
    assert!(line.contains(" ended - nothing landed, nothing ejected"));
    line
}

// Asserts FOREIGN_RED_EJECTS_NOTHING.named_file_ends_batch.
// Asserts FOREIGN_RED_EJECTS_NOTHING.foreign_row_ejects_nothing.
// Asserts FOREIGN_RED_EJECTS_NOTHING.tip_asked_before_batch.
#[test]
fn a_row_on_a_file_no_change_holds_ends_the_batch_saying_it_once_and_waits_on_its_snapshot() {
    let dir = bare("lane-unowned-once");
    let l = lane(dir.path());
    let all = |_: &str| true;
    let line = ended(&l, "lane-1", &row(TAKEN), &all, &[])
        .unwrap()
        .unwrap();
    assert!(line.contains(&format!("feature 461-x's spec: {PART}")));
    assert!(line.contains("make file-staged") && line.contains("make task-add"));
    let said = &of(dir.path(), EVENT)[0];
    assert_eq!(
        (&said["frozen"], &said["files"]),
        (&json!("d1"), &json!([PART]))
    );
    assert!(waits(&log::read(dir.path()), "d1"));
    quiet_end(&l, "lane-1", 1).unwrap();
    assert_eq!(of(dir.path(), "landed")[0]["landed"], json!([]));
    // the same files refusing the next batch say nothing new
    assert_eq!(ended(&l, "lane-2", &row(TAKEN), &all, &[]), Ok(None));
    assert!(of(dir.path(), "owed").is_empty() && of(dir.path(), "eject").is_empty());
}

// The reader where no repository answers: no change's files and no writer read, the row's feature its owner.
// Asserts FOREIGN_RED_EJECTS_NOTHING.named_file_ends_batch.
#[test]
fn a_refusal_read_where_no_commit_is_ends_the_batch_on_its_row_s_feature() {
    let dir = bare("lane-unowned-read");
    let l = lane(dir.path());
    let fields =
        json!({"batch": "lane-1", "mode": crate::lines::MODE, "snapshot": "d1", "changes": ["c1"]});
    l.append("batch", &fields).unwrap();
    let text = row(TAKEN);
    let reds = attribute::reds(&[], ("", ""), &Place::read(l.common, &[]), &text);
    let units: Vec<String> = reds.into_iter().map(|r| r.unit).collect();
    let out = read(&l, ("lane-1", l.common), (1, false), &units, (&text, "at"));
    assert!(matches!(out, Ok(Some(Attempt::Unowned(Some(_))))));
    let owners = format!("feature 461-x's spec: {PART}");
    assert_eq!(of(dir.path(), EVENT)[0]["owners"], owners);
}

// The same row in a batch that froze no snapshot: the runner stops, each file said with its owner.
// Asserts FOREIGN_RED_EJECTS_NOTHING.foreign_row_ejects_nothing.
#[test]
fn a_row_on_a_file_no_change_holds_stops_a_change_batch_naming_the_file_and_its_owner() {
    let dir = bare("lane-unowned-stop");
    let l = lane(dir.path());
    l.append("batch", &json!({"batch": "lane-1", "changes": ["c1"]}))
        .unwrap();
    let text = row(TAKEN);
    let reds = attribute::reds(&[], ("", ""), &Place::read(l.common, &[]), &text);
    let units: Vec<String> = reds.into_iter().map(|r| r.unit).collect();
    let out = read(&l, ("lane-1", l.common), (1, false), &units, (&text, "at"));
    let err = out.err().unwrap();
    let named = format!("feature 461-x's spec: {PART} - the runner stopped");
    assert!(err.contains(&named), "{err}");
    assert!(of(dir.path(), "eject").is_empty());
}

// Where `develop` answers every unit, nothing is left to the session; a unit owed anywhere, or another row beside it, keeps the
// session's step.
// Asserts RECORD_CHECKS_OWED_BY_WORDS.answered_elsewhere_named.
// Asserts FOREIGN_RED_EJECTS_NOTHING.named_file_ends_batch.
#[test]
fn a_record_row_answered_only_at_develop_s_content_is_the_session_s_only_beside_what_is_owed_anywhere(
) {
    let whole = end_line(&[&record_row(2, 2)]);
    assert!(whole.contains("nothing is the session's to do"), "{whole}");
    assert!(whole.contains(STALE) && !whole.contains("make file-staged"));
    let part = end_line(&[&record_row(3, 1)]);
    let said = format!("1 of the record gate's 3 owed unit(s) answered only at develop's content ({STALE}), the other 2 owed at any content");
    assert!(part.contains(&said) && part.contains("make file-staged"));
    let beside = end_line(&[TAKEN, &record_row(1, 1)]);
    let said = format!(
        "1 of the record gate's 1 owed unit(s) answered only at develop's content ({STALE})"
    );
    assert!(beside.contains(&said) && beside.contains(PART), "{beside}");
    assert!(!beside.contains("nothing is the session's to do"));
}

// The stop on the pathless row names the change that a row beside it names; with no such row the batch waits on `develop`.
// Asserts FOREIGN_RED_EJECTS_NOTHING.no_file_waits_on_develop.
#[test]
fn a_stop_on_a_pathless_row_names_the_change_a_row_beside_it_names_else_waits_on_develop() {
    let pathless = "entry-gate.sh: RECORD GATE: the delta owes record checks that have no answer at the content being pushed. | record-owed: 4 unit(s) owed";
    let beside = "push-checks: sync-with-main: a process ident's directory is incomplete (above) - it said: check-process-idents: a.txt:25: the setting WHOLE cites no process decision";
    let dir = bare("lane-unowned-beside");
    let l = lane(dir.path());
    let text = row(&format!("{pathless}\n  {beside}"));
    let stops = |u: &str| u.contains("entry-gate.sh");
    let stop = ended(&l, "lane-1", &text, &stops, &["a.txt", "b.txt"]).unwrap_err();
    assert!(stop.contains("a row naming no change of the batch (first-pass entry-gate.sh"));
    let said = " names the batch's c1 (461 T01), routed to it once the row(s) naming no change clear - the runner stopped";
    assert!(stop.contains(" - beside it, first-pass push-checks") && stop.contains(said));
    assert!(of(dir.path(), develop::WAIT).is_empty());
    // `develop` not past the snapshot: the stop a resume reads
    assert_eq!(of(dir.path(), past::STALE).len(), 1);
    let stop = ended(&l, "lane-2", &row(pathless), &stops, &["a.txt"]).unwrap_err();
    assert!(stop.contains("waits for develop to move past its snapshot"));
    assert_eq!(of(dir.path(), develop::WAIT)[0]["state"], "pending");
    // `develop` moved past the snapshot while the attempt ran: the batch ends to form again on its tip, with no stop
    let files = ["a.txt", "b.txt"];
    let line = ended_at(&l, "lane-3", &text, &stops, &files, Some("d2")).unwrap();
    assert!(line
        .unwrap()
        .contains("develop has moved past its snapshot to d2"));
    assert_eq!(of(dir.path(), develop::REFORMED)[0]["develop"], "d2");
}

// Rows that name no change, with no row beside them, and `develop` past the snapshot already: the batch ends at once to form again on
// the tip, and the runner does not stop. A batch that was itself formed again so, and is refused so once more, waits on `develop`.
// Asserts FOREIGN_RED_EJECTS_NOTHING.stale_snapshot_reforms.
#[test]
fn a_refusal_naming_no_change_with_develop_past_the_snapshot_re_forms_the_batch_at_once() {
    let pathless = "entry-gate.sh: RECORD GATE: the delta owes record checks that have no answer at the content being pushed. | record-owed: 4 unit(s) owed";
    let dir = bare("lane-unowned-at-once");
    let l = lane(dir.path());
    let at = |id: &str, tip: &str| {
        let stops = |u: &str| u.contains("entry-gate.sh");
        ended_at(&l, id, &row(pathless), &stops, &["a.txt"], Some(tip))
    };
    let line = at("lane-1", "d2").unwrap().unwrap();
    assert!(line.contains("develop has moved past its snapshot to d2"));
    assert!(of(dir.path(), develop::WAIT).is_empty());
    assert_eq!(of(dir.path(), develop::REFORMED)[0]["develop"], "d2");
    let stop = at("lane-2", "d3").unwrap_err();
    assert!(stop.contains("it is the batch re-formed once"), "{stop}");
    assert_eq!(of(dir.path(), develop::WAIT)[0]["state"], "rebuilt");
    assert_eq!(of(dir.path(), develop::REFORMED).len(), 1);
}

// An md-size red on a file that two changes grew ends the batch as a file no change holds does, and says how many hold it.
// Asserts FOREIGN_RED_EJECTS_NOTHING.shared_growth_no_builders.
#[test]
fn an_md_size_row_on_a_file_two_changes_hold_ends_the_batch_saying_so() {
    let text = "md-size: docs/shared.md is 33,443 bytes, past its recorded 25,108: its tool does not roll over yet - build that roll-over now.\nGATE FAILED: preflight\n";
    let dir = bare("lane-unowned-md-size");
    let l = lane(dir.path());
    let files = ["docs/shared.md"; 2];
    let line = ended(&l, "lane-1", text, &|_| true, &files)
        .unwrap()
        .unwrap();
    assert!(line.contains("(docs/shared.md md-size)"), "{line}");
    assert!(line.contains("docs/shared.md is held by 2 of the batch's changes"));
}

// A part refused on a row naming no change, where its whole set was red on content no change wrote, ends the batch once `develop` is
// past the snapshot, although the row names a file. In a bisection of any other red such a row is the part's own red.
// Asserts FOREIGN_RED_EJECTS_NOTHING.foreign_row_ejects_nothing.
#[test]
fn a_bisection_s_part_refused_on_no_change_s_row_ends_the_batch_where_its_red_was_no_change_s_else_is_its_red(
) {
    let dir = bare("lane-unowned-part");
    let l = lane(dir.path());
    let text = row(TAKEN);
    let mark = |id: &str| {
        let red = json!({"batch": id, "n": 1, "frozen": "d1", "red": true});
        l.append(past::STALE, &red).unwrap();
    };
    mark("lane-1");
    let line = part(&l, "lane-1", &text, Some("d2")).unwrap().unwrap();
    assert!(line.contains("refused at attempt 2 on a row naming no change"));
    assert!(line.contains("develop has moved past its snapshot to d2"));
    // a part refused on a row naming a file is that part's red and no stop, whether its red is marked and `develop` stands at the
    // snapshot, or its red is not marked and `develop` is past it
    mark("lane-2");
    assert_eq!(part(&l, "lane-2", &text, None), Err(PART_RED.to_owned()));
    let stale = of(dir.path(), past::STALE).pop().unwrap();
    assert_eq!((&stale["n"], &stale["red"]), (&json!(2), &json!(false)));
    assert_eq!(
        part(&l, "lane-3", &text, Some("d2")),
        Err(PART_RED.to_owned())
    );
    assert_eq!(of(dir.path(), past::STALE).len(), 3);
    assert_eq!(of(dir.path(), develop::REFORMED).len(), 1);
    assert!(of(dir.path(), "owed").is_empty(), "no stop");
    // a row naming no file (a lock, an owed round) says nothing of the part: it stops the runner
    let pathless = row("entry-gate.sh: RECORD GATE: the delta owes record checks that have no answer at the content being pushed.");
    let stop = part(&l, "lane-4", &pathless, None).unwrap_err();
    assert!(stop.contains("the runner stopped"), "{stop}");
}

// The words beside a stop, read from reds of every kind: a file one change grew is no shared growth, and only a row is said beside.
// Asserts FOREIGN_RED_EJECTS_NOTHING.shared_growth_no_builders.
#[test]
fn a_file_one_change_holds_is_not_shared_and_a_red_that_is_no_row_is_not_said_beside() {
    let size = "md-size: docs/shared.md is 33,443 bytes, past its recorded 25,108: its tool does not roll over yet - build that roll-over now.\nGATE FAILED: preflight\n";
    let grown = reds(&[phase("test", "docs")], size);
    let rows = strings(&["docs/shared.md md-size"]);
    let change = |c: &str| {
        let files = strings(&["docs/shared.md"]);
        (
            c.to_owned(),
            attribute::Change {
                files,
                tasks: Vec::new(),
            },
        )
    };
    assert_eq!(shared(&grown, &[change("c1")], &rows), "");
    assert!(shared(&grown, &[change("c1"), change("c2")], &rows).contains("held by 2 of"));
    let reads = Reads {
        each: &[change("c1")],
        written: &|_| String::new(),
        subject: &|_| "461 T01: one".to_owned(),
        past: &|_| Ok(None),
    };
    let said = beside(&grown, &reads, &[]);
    assert!(said.contains("docs/shared.md md-size names the batch's c1"));
    assert!(!said.contains("docs test"), "{said}");
    assert_eq!(
        ((reads.written)("c1"), (reads.past)("d1")),
        (String::new(), Ok(None))
    );
}

// Would catch a batch silenced because the one before it ended on other files.
// Asserts FOREIGN_RED_EJECTS_NOTHING.named_file_ends_batch.
#[test]
fn a_batch_refused_on_other_files_than_the_one_before_it_says_its_own_line() {
    let dir = bare("lane-unowned-other");
    let l = lane(dir.path());
    let all = |_: &str| true;
    let other = "x-gate.sh: docs/shared.md is wrong";
    for (id, text) in [("lane-1", TAKEN), ("lane-2", other)] {
        let line = ended(&l, id, &row(text), &all, &[]).unwrap();
        assert!(line.is_some(), "{id}");
        quiet_end(&l, id, 1).unwrap();
    }
    // the last batch's own files, not an earlier one's
    assert!(ended(&l, "lane-3", &row(TAKEN), &all, &[])
        .unwrap()
        .is_some());
}

// Two rows on one file name it once, and a command a row quotes is said once, a quoted word that is no `make` not at all.
// Asserts FOREIGN_RED_EJECTS_NOTHING.named_file_ends_batch.
#[test]
fn two_rows_name_a_file_and_a_command_once() {
    let again = TAKEN.replace("push-checks", "spec-checks");
    let line = end_line(&[TAKEN, &again, "x-gate.sh: `a.txt` is wrong"]);
    assert_eq!(line.matches("feature 461-x's spec: ").count(), 1, "{line}");
    let commands = line.split(", or as the row says: ").nth(1).unwrap();
    assert_eq!(commands.matches("make task-add").count(), 1, "{line}");
    assert!(!commands.contains("`a.txt`"), "{line}");
    let other = record_row(2, 1).replace("entry-gate.sh", "record-gate.sh");
    let twice = end_line(&[&record_row(2, 1), &other]);
    let said = format!(
        "2 of the record gate's 4 owed unit(s) answered only at develop's content ({STALE})"
    );
    assert!(twice.contains(&said), "{twice}");
}

// Would catch a file that only commits of the batch's own wrote said to be main's own or a feature's spec's, and one of them named where
// a filing wrote the file too.
// Asserts FOREIGN_RED_EJECTS_NOTHING.named_file_ends_batch.
#[test]
fn a_file_only_the_batch_s_own_commits_wrote_is_said_to_be_the_last_one_s() {
    let own = [
        ("f1", "fix-up"),
        ("e1", "review-only commit"),
        ("c1", "change"),
    ];
    let batch = own.map(|(sha, kind)| (sha.to_owned(), kind));
    let file = "specs/open/features/461-x/spec.md".to_owned();
    let said = |log: &str| by_owner(std::slice::from_ref(&file), &batch, &|_| log.to_owned());
    for (sha, kind) in own {
        let named = format!("the batch's own {kind} {sha} (\"s\"): {file}");
        assert_eq!(said(&format!("{sha}\ts\nc1\tt\n")), named);
    }
    let filing = format!("the session's filing 99 (\"c\"): {file}");
    assert_eq!(said("f1\ts\n99\tc\n"), filing);
    assert_eq!(said(""), format!("feature 461-x's spec: {file}"));
}

// Would catch a batch ended on a file its own fix-up wrote last with that fix-up named the session's filing, which would send the
// session to mend a commit it never made; and one whose dropped fix-up is still passed over.
// Asserts FOREIGN_RED_EJECTS_NOTHING.named_file_ends_batch.
#[test]
fn a_batch_s_own_fix_up_is_not_the_owner_of_a_file_a_filing_wrote() {
    let fix = "f1f1f1f1f1";
    let owners = |code: i32| {
        let dir = bare("lane-unowned-fixup");
        let l = lane(dir.path());
        let fields = json!({"batch": "lane-1", "mode": crate::lines::MODE, "snapshot": "d1", "changes": ["c1"]});
        l.append("batch", &fields).unwrap();
        l.append("fixup", &json!({"batch": "lane-1"})).unwrap();
        let fixed = json!({"batch": "lane-1", "commit": fix, "code": code});
        l.append("fixed", &fixed).unwrap();
        let text = row(TAKEN);
        let reds = attribute::reds(&[], ("", ""), &Place::read(l.common, &[]), &text);
        let units: Vec<String> = reds.into_iter().map(|r| r.unit).collect();
        let reads = Reads {
            each: &[],
            written: &|_| format!("{fix}\tlane-1 fix-up\n{FILED}\tc\n"),
            subject: &|_| String::new(),
            past: &|_| Ok(None),
        };
        let at = ("lane-1", l.common);
        refused(&l, at, (1, false), &units, (&text, "at"), &reads).unwrap();
        of(dir.path(), EVENT)[0]["owners"].clone()
    };
    let filing = format!("the session's filing {} (\"c\"): {PART}", short(FILED));
    assert_eq!(owners(0), filing);
    let dropped = format!(
        "the session's filing {} (\"lane-1 fix-up\"): {PART}",
        short(fix)
    );
    assert_eq!(owners(1), dropped);
}

// Would catch a pick of the batch's own commit left under its own sha, and a commit of another author, time or subject read as one.
// Asserts FOREIGN_RED_EJECTS_NOTHING.named_file_ends_batch.
#[test]
fn a_pick_of_the_batch_s_commit_is_read_as_that_commit_and_a_commit_that_differs_from_it_is_not() {
    let own = [("a0".to_owned(), "a\0a@x\x001\0461 T01: one".to_owned())];
    let log = "c0\ta\0a@x\x001\0461 T01: one\nc1\ta\0a@x\x002\0461 T01: one\nc2\ta\0a@x\x001\0two\tparts\n";
    assert_eq!(
        copied(log, &own),
        "a0\t461 T01: one\nc1\t461 T01: one\nc2\ttwo\tparts\n"
    );
    assert_eq!(copied("", &own), "");
}
