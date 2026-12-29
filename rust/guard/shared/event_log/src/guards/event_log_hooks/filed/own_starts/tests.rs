use std::io::Write as _;
use std::path::Path;

use serde_json::{json, Value};

use super::{read, Start};
use karo_base::transcript::grown::forget;
use karo_os::tempdir::TempDir;

const LOG: &str = ".git/task-starts.jsonl";
const KEPT: &str = ".git/karo-kept-starts";

fn add(d: &Path, row: &Value) {
    let mut to = std::fs::OpenOptions::new();
    let mut f = to.append(true).create(true).open(d.join(LOG)).unwrap();
    writeln!(f, "{row}").unwrap();
}

fn start(task: &str, tree: &str) -> Value {
    json!({"feature": "9-x", "task": task, "utc": "2026-11-25T01:00:00Z", "tree": tree})
}

fn undo(task: &str, tree: &str) -> Value {
    json!({"unstart": {"feature": "9-x", "task": task}, "tree": tree, "utc": "2026-11-25T02:00:00Z"})
}

// The tasks read as a new process reads them, and the bytes of the log it took.
fn tasks(d: &Path) -> (Vec<String>, u64) {
    forget();
    let (starts, bytes): (Vec<Start>, u64) = read(d, &d.join(".git"));
    (starts.into_iter().map(|(_, t, _)| t).collect(), bytes)
}

fn world(name: &str) -> (TempDir, String) {
    let d = TempDir::new(name);
    std::fs::create_dir_all(d.join(".git")).unwrap();
    let here = d.to_string_lossy().into_owned();
    (d, here)
}

// Would catch a call that reads the whole start log again, and a kept reading that misses a row appended after it.
// Asserts HOOK_EVENTS_LOGGED.own_task_filed.
#[test]
fn a_call_reads_only_the_starts_appended_since_the_last() {
    let (d, here) = world("own-starts-grown");
    assert_eq!(tasks(&d), (vec![], 0), "no log");
    add(&d, &start("T1", &here));
    add(&d, &start("T2", "/no/other/tree"));
    let whole = std::fs::metadata(d.join(LOG)).unwrap().len();
    assert_eq!(tasks(&d), (vec!["T1".to_owned()], whole));
    assert_eq!(tasks(&d), (vec!["T1".to_owned()], 0));
    let next = start("T3", &here);
    add(&d, &next);
    let more = next.to_string().len() as u64 + 1;
    assert_eq!(tasks(&d), (vec!["T1".to_owned(), "T3".to_owned()], more));
    let at = |d: &Path| read(d, &d.join(".git")).0[0].2;
    assert_eq!(at(&d), karo_os::iso::parse("2026-11-25T01:00:00Z"));
    assert!(at(&d).is_some());
}

// Would catch a kept start that a later `unstart` no longer takes back, and one taken back by another tree's.
// Asserts HOOK_EVENTS_LOGGED.own_task_filed.
#[test]
fn a_kept_start_is_taken_back_by_its_own_trees_unstart_alone() {
    let (d, here) = world("own-starts-undone");
    add(&d, &start("T1", &here));
    add(&d, &json!({"feature": "9-x", "task": "T2"}));
    add(&d, &json!({"feature": "9-x"}));
    assert_eq!(tasks(&d).0, ["T1", "T2"]);
    add(&d, &undo("T1", "/no/other/tree"));
    assert_eq!(tasks(&d).0, ["T1", "T2"]);
    add(&d, &undo("T1", &here));
    add(&d, &undo("T2", "/no/other/tree"));
    assert_eq!(tasks(&d).0, Vec::<String>::new());
    add(&d, &start("T1", &here));
    assert_eq!(tasks(&d).0, ["T1"], "started again after the undo");
}

// Would catch a torn or foreign kept file believed, and a line that is no JSON ending the reading.
// Asserts HOOK_EVENTS_LOGGED.own_task_filed.
#[test]
fn a_kept_file_that_cannot_be_read_is_made_afresh() {
    let (d, here) = world("own-starts-torn");
    std::fs::write(d.join(LOG), "{torn\n").unwrap();
    add(&d, &start("T1", &here));
    let whole = std::fs::metadata(d.join(LOG)).unwrap().len();
    assert_eq!(tasks(&d), (vec!["T1".to_owned()], whole));
    let kept = std::fs::read_to_string(d.join(KEPT)).unwrap();
    for bad in [
        kept.replace("\"9-x\"", "9"),
        kept.replace("end\n", ""),
        "x\nend\n".to_owned(),
    ] {
        std::fs::write(d.join(KEPT), bad).unwrap();
        assert_eq!(tasks(&d), (vec!["T1".to_owned()], whole));
    }
}
