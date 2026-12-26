// A fix's state read from its tracked rows: a pending row is done where its task is ticked in the tree read, the hold on a tick lets
// pass a fix pending on a task it ticks and names one pending elsewhere, and the feature directories the coordinator's tree alone
// holds. The whole flow, from the hand-in's done row to the eject that reopens it, is the `lane` crate's flow case `flow/tests/fix.rs`.

use l7r_gate_core::ci::fixtures::task_files;
use std::path::{Path, PathBuf};

use serde_json::{json, Value};

use super::super::super::tests::{dir, put};
use super::super::{fix_hold, open_fixes};
use super::{fix_hold_landing, held_homes, of, pending, pending_in, task_of, waiting, Ticked};

// `t` of 200-a, as a landing of it ticks them.
fn mine(t: &[&str]) -> Vec<Ticked> {
    of(
        Path::new("specs/open/features/200-a"),
        &t.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>(),
    )
}

// A clone with open fixes `t1` and `t2` in 200-a, its log's last line unterminated, and feature 477-z's tasks: T175 open, T187
// ticked and archived.
fn clone(tag: &str) -> l7r_os::tempdir::Held<PathBuf> {
    let root = dir(tag);
    std::fs::create_dir_all(root.join(".git")).unwrap();
    put(
        &root,
        "specs/open/features/200-a/arbiter.jsonl",
        &format!(
            "{}\n{}",
            json!({"trigger": "t1", "fix": "open", "tooling_fix": "one"}),
            json!({"trigger": "t2", "fix": "open", "tooling_fix": "two"})
        ),
    );
    task_files(
        &root.join("specs/open/features/477-z"),
        "- [ ] T175 the chain\n",
    );
    put(
        &root,
        "specs/open/features/477-z/tasks-done.md",
        "- [x] T187 the box\n",
    );
    root
}

// A pending row of `trigger` on `task` (`<feature> <task>`), as `make arbiter-fix-done LANDING=` writes it.
fn pending_row(trigger: &str, task: &str) -> Value {
    json!({"fix_of": trigger, "status": "pending", "note": format!("{trigger} built"), "test": "tests/t.sh", "task": task, "utc": "now"})
}

// `row` appended to 200-a's log.
fn append(root: &Path, row: &Value) {
    let path = root.join("specs/open/features/200-a/arbiter.jsonl");
    let text = std::fs::read_to_string(&path).unwrap();
    std::fs::write(&path, format!("{text}\n{row}")).unwrap();
}

// A fix's rows read: the last pending row of each fix still open, a done row closing its fix, a line not JSON skipped.
// Asserts ROUND_ARBITER_RULES_AT_TRIPWIRE.fix_state_in_tracked_row.
#[test]
fn the_pending_rows_are_the_last_of_each_fix_still_open() {
    let rows = [
        json!({"trigger": "t1", "fix": "open", "tooling_fix": "one"}).to_string(),
        json!({"trigger": "t2", "fix": "open", "tooling_fix": "two"}).to_string(),
        json!({"trigger": "t3", "fix": "open", "tooling_fix": "three"}).to_string(),
        "not json".to_owned(),
        pending_row("t1", "477 T1").to_string(),
        pending_row("t1", "477 T2").to_string(),
        pending_row("t2", "477 T3").to_string(),
        json!({"fix_of": "t2", "status": "done"}).to_string(),
    ]
    .join("\n");
    assert_eq!(pending_in(&rows), vec![pending_row("t1", "477 T2")]);
    assert!(pending(Path::new("/nonexistent/specs/open/features/200-a")).is_empty());
}

// A row's task read in a tree: by its feature's number, or its directory's whole name; none where the tree holds no single
// directory of it, or the row names no task.
#[test]
fn a_row_s_task_is_found_by_its_feature_s_number_or_name() {
    let root = clone("landing-task-of");
    put(&root, "specs/open/features/477-y/tasks.md", "");
    let at = |task: &str| task_of(&json!({"task": task}), &root);
    assert_eq!(at("200 T1"), Some(("200-a".to_owned(), "T1".to_owned())));
    assert_eq!(at("200-a T1"), Some(("200-a".to_owned(), "T1".to_owned())));
    assert_eq!(at("477 T1"), None);
    assert_eq!(at("999 T1"), None);
    assert_eq!(at("T1"), None);
    assert_eq!(task_of(&json!({}), &root), None);
}

// A fix pending on a task ticked in the tree read is done there, since the hand-in that ticked the task carries the fix: neither the
// open fixes nor the closing check's hold name it. One pending on a task still open is open.
// Asserts ROUND_ARBITER_RULES_AT_TRIPWIRE.fix_state_in_tracked_row.
#[test]
fn a_fix_pending_on_a_task_ticked_in_the_tree_is_done_there() {
    let root = clone("landing-ticked");
    let a = root.join("specs/open/features/200-a");
    append(&root, &pending_row("t1", "477 T187"));
    append(&root, &pending_row("t2", "477 T175"));
    let open: Vec<String> = open_fixes(&a).into_iter().map(|(t, _)| t).collect();
    assert_eq!(open, ["t2"]);
    let hold = fix_hold(&a);
    let only_t2 = !hold.contains("t1:") && hold.contains("    t2: two\n");
    assert!(only_t2, "{hold}");
    // T175 ticks: done too
    task_files(
        &root.join("specs/open/features/477-z"),
        "- [x] T175 the chain\n",
    );
    assert!(open_fixes(&a).is_empty());
    assert_eq!(fix_hold(&a), "");
    // a directory outside any tree's specs/ reads its rows alone
    let loose = dir("landing-loose");
    put(
        &loose,
        "arbiter.jsonl",
        &format!(
            "{}\n{}\n",
            json!({"trigger": "t9", "fix": "open", "tooling_fix": "nine"}),
            pending_row("t9", "477 T187")
        ),
    );
    assert_eq!(open_fixes(&loose).len(), 1);
}

// A fix open here and pending on a task the tick does not carry is named with that task, and [`waiting`] returns its row. Where every
// fix the hold names is so, the hold tells no one to make it. One pending on a task the tick carries, of any feature, is named by
// neither.
// Asserts ROUND_ARBITER_RULES_AT_TRIPWIRE.fix_held.
#[test]
fn a_fix_pending_on_a_task_the_tick_lacks_is_named_with_that_task_and_nothing_is_asked_made() {
    let root = clone("landing-waiting");
    let a = root.join("specs/open/features/200-a");
    append(&root, &pending_row("t1", "477 T175"));
    // t2 open and not made: the hold asks it made, and names t1's row beside it
    let hold = fix_hold_landing(&a, &root, &mine(&["T25"]), &[]);
    assert!(hold.contains("    t1: one\n      made, pending on 477 T175: done where that task's hand-in ticks it - this tick waits for it\n"), "{hold}");
    assert!(hold.contains("    t2: two\n  made:"), "{hold}");
    assert_eq!(
        waiting(&a, &root, &mine(&["T25"]), &[]),
        vec![pending_row("t1", "477 T175")]
    );
    // t2 made and pending on a task of this tick: carried; t1 alone is held, and nothing is asked made
    append(&root, &pending_row("t2", "200 T25"));
    let hold = fix_hold_landing(&a, &root, &mine(&["T25"]), &[]);
    let made =
        "the round arbiter's tooling fix is open - made, and pending on a task not ticked here";
    assert!(hold.starts_with(made), "{hold}");
    let neither = !hold.contains("t2:") && !hold.contains("make arbiter-fix-done");
    assert!(neither, "{hold}");
    // the tick of 477-z T175 carries it: no hold, nothing waiting
    let with = [
        mine(&["T25"]),
        vec![("477-z".to_owned(), "T175".to_owned())],
    ]
    .concat();
    assert_eq!(fix_hold_landing(&a, &root, &with, &[]), "");
    assert!(waiting(&a, &root, &with, &[]).is_empty());
}

// The feature directories of the coordinator's tree that a pool tree lacks (one `make file-staged` held back) are its held homes; the
// coordinator's tree itself has none.
#[test]
fn the_clone_s_directories_a_tree_lacks_are_its_held_homes() {
    let root = clone("landing-held-home");
    let lane = root.join("lane");
    put(&root, ".git/worktrees/lane/commondir", "../..\n");
    let gitdir = root.join(".git/worktrees/lane");
    put(&lane, ".git", &format!("gitdir: {}\n", gitdir.display()));
    put(&lane, "specs/open/features/477-z/tasks.md", "");
    assert_eq!(
        held_homes(&lane),
        vec![root.join("specs/open/features/200-a")]
    );
    // two held back, in their names' order
    put(&root, "specs/open/features/100-b/tasks.md", "");
    let both = vec![
        root.join("specs/open/features/100-b"),
        root.join("specs/open/features/200-a"),
    ];
    assert_eq!(held_homes(&lane), both);
    assert!(held_homes(&root).is_empty());
}

// A fix row naming a task that was moved to another feature is read as the task it moved to, in its new feature's directory, its old
// one gone.
#[test]
fn a_row_naming_a_moved_task_is_read_as_its_new_reference() {
    let root = clone("landing-task-moved");
    put(&root, "specs/open/features/489-next/tasks.md", "");
    put(
        &root,
        l7r_records::features::moved::MAP,
        "300 T241\t489 T7\t2026-12-17\n301 T1\t777 T1\t2026-12-17\n300 T9\tS7\t2026-12-25\n",
    );
    let at = |task: &str| task_of(&json!({"task": task}), &root);
    assert_eq!(
        at("300 T241"),
        Some(("489-next".to_owned(), "T7".to_owned()))
    );
    assert_eq!(
        at("300-lane T241"),
        Some(("489-next".to_owned(), "T7".to_owned()))
    );
    // moved to a standalone task: read in the standalone tasks' home, which no list of the features holds
    assert_eq!(
        at("300 T9"),
        Some(("standalone-tasks".to_owned(), "S7".to_owned()))
    );
    assert_eq!(at("300 T5"), None);
    // moved to a number no directory holds: read as no task, not guessed
    assert_eq!(at("301 T1"), None);
}

// A fix whose own task a builder's tree holds leaves the feature's other ticks alone. It holds them again once no one works it, and
// holds the feature's closing throughout.
// Asserts ROUND_ARBITER_RULES_AT_TRIPWIRE.fix_held.
#[test]
fn a_fix_whose_task_is_worked_holds_no_other_tick() {
    let root = clone("landing-worked");
    let a = root.join("specs/open/features/200-a");
    append(&root, &pending_row("t1", "477 T175"));
    let pool = |tasks: &[&str]| {
        let held =
            json!({"trees": [{"tree": "/w/b1", "feature": "477", "tasks": tasks, "since": "now"}]});
        let file = root.join(".git").join(l7r_text::builder_pool::FILE);
        std::fs::write(file, held.to_string()).unwrap();
    };
    let ticks = ["T25".to_owned()];
    pool(&["T175"]);
    let hold = fix_hold_landing(&a, &root, &mine(&["T25"]), &ticks);
    assert!(hold.contains("t2: two") && !hold.contains("t1:"), "{hold}");
    let closing = fix_hold_landing(&a, &root, &mine(&["T25"]), &[]);
    assert!(closing.contains("t1: one"), "{closing}");
    pool(&[]);
    let hold = fix_hold_landing(&a, &root, &mine(&["T25"]), &ticks);
    assert!(hold.contains("t1: one"), "{hold}");
}
