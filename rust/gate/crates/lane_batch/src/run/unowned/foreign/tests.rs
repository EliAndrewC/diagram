// A red on content no change of the batch wrote, its lines and deltas held in memory. The reader and the ends on a real repository are
// in `src/tests/unowned.rs`.

use super::*;
use crate::run::fixup::tests::strings;
use karo_os::tempdir::TempDir;
use serde_json::json;

const ROWS: &str = "rust/gate/crates/checks/md-size-baseline.jsonl";
const DEAD: &str = "md-size: rust/gate/crates/checks/md-size-baseline.jsonl names specs/open/features/476-a/plan-done.md, no file - a moved file's row takes its new path, a removed file's row goes.";
const OTHER: &str = "check-x: docs/a.md: refused here";

// `said` read beside one change writing `files`, whose commit adds `adds` to each file asked.
fn read_of(said: &[&str], files: &[&str], adds: &str) -> Option<Wrote> {
    let dir = TempDir::new("lane-foreign");
    std::fs::create_dir_all(dir.path().join("docs")).unwrap();
    std::fs::write(dir.path().join("docs/a.md"), "a\n").unwrap();
    let change = Change {
        files: strings(files),
        tasks: Vec::new(),
    };
    let each = [("c1".to_owned(), change)];
    foreign(dir.path(), &strings(said), &each, &|_, _| adds.to_owned())
}

// A change to another row of the baseline, or to a file beside the missing one, wrote neither the row nor the file.
// Asserts FOREIGN_RED_EJECTS_NOTHING.whole_red_reforms.
#[test]
fn a_dangling_row_is_a_change_s_only_where_it_wrote_that_row_or_its_file() {
    let row = |files: &[&str], adds: &str| read_of(&[DEAD], files, adds);
    assert_eq!(row(&["a.txt"], ""), Some(Wrote::Row));
    assert_eq!(
        row(&["specs/open/features/476-a/tasks.md"], ""),
        Some(Wrote::Row)
    );
    assert_eq!(row(&[ROWS], "+{\"file\": \"b.md\"}"), Some(Wrote::Row));
    assert_eq!(
        row(&[ROWS], "+specs/open/features/476-a/plan-done.md"),
        None
    );
    assert_eq!(row(&["specs/open/features/476-a/plan-done.md"], ""), None);
}

// Asserts FOREIGN_RED_EJECTS_NOTHING.whole_red_reforms.
#[test]
fn a_refusal_naming_a_file_is_a_change_s_that_wrote_it_and_one_naming_none_is_not_read() {
    assert_eq!(read_of(&[DEAD, OTHER], &["b.md"], ""), Some(Wrote::File));
    assert_eq!(read_of(&[OTHER, DEAD], &["docs/a.md"], ""), None);
    assert_eq!(read_of(&["some tool failed"], &["b.md"], ""), None);
    assert_eq!(read_of(&[], &["b.md"], ""), None);
}

// The mark stands for its own bisection alone: a change held out since, or another batch's, is another red's.
#[test]
fn a_bisection_is_of_such_a_red_till_a_change_is_held_out() {
    let mark = json!({"event": STALE, "batch": "lane-1", "red": true});
    let stop = json!({"event": STALE, "batch": "lane-1", "red": false});
    let held = json!({"event": HELD_OUT, "batch": "lane-1"});
    let is = |lines: &[&Value]| {
        let lines: Vec<Value> = lines.iter().map(|x| (*x).clone()).collect();
        halved(&lines, "lane-1")
    };
    assert!(is(&[&mark]) && is(&[&held, &mark, &stop]));
    assert!(!is(&[]) && !is(&[&stop]) && !is(&[&mark, &held]));
    assert!(!halved(&[mark], "lane-2"));
}

// The red of attempt `at` naming `unit`, or no unit at all.
fn red_of(unit: &str, at: &str) -> Redden {
    let units = strings(&[unit]);
    Redden {
        n: 1,
        attempt: at.to_owned(),
        units: units.into_iter().filter(|u| !u.is_empty()).collect(),
        reds: Vec::new(),
        one_pass: Vec::new(),
        verdict: crate::attribute::Verdict::Unplaced,
        review: Vec::new(),
        own: Vec::new(),
        stray: crate::attribute::Verdict::Unplaced,
        lint: crate::run::fixup::head::Lint::default(),
    }
}

// Would catch a red that names its units read as one on content no change wrote: only a red naming none is read so.
// Asserts FOREIGN_RED_EJECTS_NOTHING.whole_red_reforms.
#[test]
fn a_red_naming_its_units_is_not_read_as_foreign() {
    let t = karo_os::tempdir::TempDir::new("lane-foreign-units");
    let l = super::super::super::Lane {
        common: t.path(),
        now: &|| 0.0,
        env: &|_| None,
        moved: Box::leak(Box::default()),
    };
    let r = red_of("rust/gate/crates/land lint", "");
    let read = super::ended(&l, ("lane-1", "d"), t.path(), &r);
    assert_eq!(read, Ok(None));
    // a red naming no unit whose output holds no refusal is not read either: it is bisected
    let r = red_of("", &t.path().join("no-such.log").to_string_lossy());
    assert_eq!(super::ended(&l, ("lane-1", "d"), t.path(), &r), Ok(None));
    // the lane's seams as this test set them
    assert_eq!(((l.now)(), (l.env)("X")), (0.0, None));
}

// Would catch a batch formed again without end on the same file's row, or one ended on a red no one can call foreign.
// Asserts FOREIGN_RED_EJECTS_NOTHING.whole_red_reforms.
#[test]
fn a_foreign_file_s_red_is_bisected_once_its_batch_was_formed_again() {
    assert!(bisected(None, &|| false));
    assert!(!bisected(Some(Wrote::File), &|| false));
    assert!(bisected(Some(Wrote::File), &|| true));
    assert!(!bisected(Some(Wrote::Row), &|| true));
}
