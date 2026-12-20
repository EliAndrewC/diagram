// A red on content no change of the batch wrote, its lines and deltas held in memory (497 T84); the reader and the ends on a real
// repository are `tests/snapshot/seams.rs`'s.

use super::*;
use crate::run::fixup::tests::strings;
use l7r_base::tempdir::TempDir;
use serde_json::json;

const ROWS: &str = "docs/settings/md-size-baseline.jsonl";
const DEAD: &str = "md-size: docs/settings/md-size-baseline.jsonl names specs/476-a/plan-done.md, no file - a moved file's row takes its new path, a removed file's row goes.";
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

// Lane-625's two rows: a change to another row of the baseline, or to a file beside the missing one, wrote neither.
#[test]
fn a_dangling_row_is_a_change_s_only_where_it_wrote_that_row_or_its_file() {
    let row = |files: &[&str], adds: &str| read_of(&[DEAD], files, adds);
    assert_eq!(row(&["a.txt"], ""), Some(Wrote::Row));
    assert_eq!(row(&["specs/476-a/tasks.md"], ""), Some(Wrote::Row));
    assert_eq!(row(&[ROWS], "+{\"file\": \"b.md\"}"), Some(Wrote::Row));
    assert_eq!(row(&[ROWS], "+specs/476-a/plan-done.md"), None);
    assert_eq!(row(&["specs/476-a/plan-done.md"], ""), None);
}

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
