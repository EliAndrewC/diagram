// The ticks a fix pending elsewhere holds, read from a candidate's spec files alone.

use karo_os::tempdir::TempDir;
use serde_json::json;

use super::*;

// 461's tasks: the open ones, and the finished.
type Tasks<'t> = (&'t [&'t str], &'t [&'t str]);
const OPEN: Tasks = (&["T01 one", "T02 two", "T03 three"], &[]);
const TICKED: Tasks = (&["T02 two", "T03 three"], &["T01 one"]);

fn put(tree: &Path, p: &str, text: &str) {
    let at = tree.join(p);
    std::fs::create_dir_all(at.parent().unwrap()).unwrap();
    std::fs::write(at, text).unwrap();
}

// A candidate of features 461, its tasks `open` and `done`, and 462, 461's fix `ask:x` open and pending on `on`.
fn candidate((open, done): Tasks, on: &str) -> TempDir {
    let dir = TempDir::new("lane-pending");
    let ruling = json!({"trigger": "ask:x", "fix": "open", "tooling_fix": "the fix"});
    let row = json!({"fix_of": "ask:x", "status": "pending", "note": "n", "test": "t", "task": on});
    let t = dir.path();
    put(
        t,
        "specs/open/features/461-x/arbiter.jsonl",
        &format!("{ruling}\n{row}\n"),
    );
    karo_gate_core::ci::fixtures::tasks(t, "specs/open/features/461-x", open);
    karo_gate_core::ci::fixtures::tasks_done(t, "specs/open/features/461-x", done);
    karo_gate_core::ci::fixtures::tasks(t, "specs/open/features/462-y", &["T01 one", "T02 two"]);
    dir
}

fn change(tasks: &[&str]) -> HandIn {
    HandIn {
        feature: "461".to_owned(),
        tasks: tasks.iter().map(|t| (*t).to_owned()).collect(),
        commit: format!("c-{}", tasks.join("-")),
        at: String::new(),
        repair_of: None,
        build_half: false,
    }
}

// The indexes of the changes of `todo` held in `tree`.
fn of(tree: &TempDir, todo: &[&HandIn]) -> Vec<usize> {
    held(tree.path(), todo)
        .into_iter()
        .map(|(i, _)| i)
        .collect()
}

// A pending row is said by its fix and the task it names.
// Asserts ROUND_ARBITER_RULES_AT_TRIPWIRE.fix_held.
#[test]
fn a_pending_row_is_said_by_its_fix_and_task() {
    let e = json!({"fix_of": "ask:r1", "status": "pending", "task": "477 T9"});
    assert_eq!(
        said(&e),
        "ask:r1 is made and pending on 477 T9, which this batch does not tick"
    );
}

// Asserts ROUND_ARBITER_RULES_AT_TRIPWIRE.fix_held.
#[test]
fn each_change_still_to_tick_is_held_by_a_fix_pending_on_a_task_outside_the_batch() {
    let dir = candidate(OPEN, "462 T01");
    let (one, two) = (change(&["T01"]), change(&["T02"]));
    let waits = held(dir.path(), &[&one, &two]);
    assert_eq!(waits.iter().map(|(i, _)| *i).collect::<Vec<_>>(), [0, 1]);
    let row = &waits[0].1;
    assert!(row.starts_with("461 T01: tick held before the gate"));
    assert!(row.contains("ask:x is made and pending on 462 T01"));
}

// The batch that carries the task the fix is pending on holds nothing back: the fix lands with it.
// Asserts ROUND_ARBITER_RULES_AT_TRIPWIRE.fix_held.
#[test]
fn a_fix_pending_on_a_task_of_the_batch_holds_nothing() {
    let dir = candidate(OPEN, "461 T03");
    let (one, three) = (change(&["T01"]), change(&["T03"]));
    assert!(of(&dir, &[&one, &three]).is_empty());
    assert_eq!(of(&dir, &[&one]), [0]);
}

// A change promoted and ticked on develop ticks nothing at its landing, whether its box is flat or in an archive part.
// Asserts ROUND_ARBITER_RULES_AT_TRIPWIRE.fix_held.
#[test]
fn a_change_already_ticked_is_not_held_its_box_flat_or_in_an_archive_part() {
    let (one, two) = (change(&["T01"]), change(&["T02"]));
    let flat = candidate(TICKED, "462 T01");
    assert_eq!(of(&flat, &[&one, &two]), [1]);
    let archived = candidate((&["T02 two", "T03 three"], &[]), "462 T01");
    let part = "tasks-done/001-T01-T01.md";
    let index = json!({"parts": {"tasks-done.md": [part]}}).to_string();
    let at = archived.path();
    put(at, "specs/open/features/461-x/archive/index.json", &index);
    let text = "# 461-x tasks-done.md, part 1\n\n- [x] T01 one\n";
    put(
        at,
        &format!("specs/open/features/461-x/archive/{part}"),
        text,
    );
    assert_eq!(of(&archived, &[&one, &two]), [1]);
}

// A change is held only by the features it still ticks.
// Asserts ROUND_ARBITER_RULES_AT_TRIPWIRE.fix_held.
#[test]
fn a_change_of_two_features_ticked_in_the_one_a_fix_holds_is_not_held() {
    let dir = candidate(TICKED, "462 T01");
    let both = change(&["T01", "462:T02"]);
    assert_eq!(of(&dir, &[&both, &change(&["T03"])]), [1]);
}

// Where the fix's task is in a builder's tree, only the ruling's own task is held, as the first pass reads it.
// Asserts ROUND_ARBITER_RULES_AT_TRIPWIRE.fix_held.
#[test]
fn a_fix_whose_task_a_builder_holds_holds_the_ruling_s_task_alone() {
    use karo_text::builder_pool::{write, Tree};
    let dir = candidate(OPEN, "462 T01");
    let asked = json!({"trigger": "ask:x", "fix": "open", "tooling_fix": "the fix", "asked": "461 T02 stands still"});
    let row = json!({"fix_of": "ask:x", "status": "pending", "task": "462 T01"});
    let log = format!("{asked}\n{row}\n");
    put(dir.path(), "specs/open/features/461-x/arbiter.jsonl", &log);
    let (one, two) = (change(&["T01"]), change(&["T02"]));
    assert_eq!(of(&dir, &[&one, &two]), [0, 1]);
    let common = dir.path().join(".git");
    std::fs::create_dir_all(&common).unwrap();
    let held = Tree {
        tree: "/nonexistent/b1".into(),
        feature: "462".to_owned(),
        tasks: vec!["T01".to_owned()],
        since: String::new(),
    };
    write(&common, &[held]).unwrap();
    assert_eq!(of(&dir, &[&one, &two]), [1]);
}
