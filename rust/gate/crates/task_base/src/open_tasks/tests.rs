// The open tasks read as one text, and the GM review line ticked.

use super::*;
use l7r_gate_core::ci::fixtures::put;

// Catches an open task's line in tasks.md read as a task, a task's file or the GM review line left out, and a feature with no tasks.md
// refused.
// Asserts TASK_IS_ITS_OWN_FILE.line_not_read.
#[test]
fn the_open_tasks_are_the_files_and_the_review_line() {
    let t = l7r_os::tempdir::TempDir::new("open-tasks-whole");
    let d = t.join("specs/open/features/9001-x");
    let file = "---\nid: F9001.T02\ntitle: two\ntype: Lane\n---\n";
    put(&d, "tasks/F9001.T02.md", file);
    let own = "- [ ] T02 [touches: none] two\n";
    assert_eq!(whole(&d).unwrap(), own);
    let list = "# Tasks\n\n- [ ] T01 one\n      research: rendering\n\n- [ ] GM review (x)\n";
    put(&d, "tasks.md", list);
    let read = format!("# Tasks\n\n\n- [ ] GM review (x)\n{own}");
    assert_eq!(whole(&d).unwrap(), read);
}

// Catches a tick of the review line that takes any other line with it, or writes where there is none: the list keeps that line.
// Asserts TASK_IS_ITS_OWN_FILE.line_not_read.
#[test]
fn the_review_line_is_ticked_and_all_else_kept() {
    let t = l7r_os::tempdir::TempDir::new("open-tasks-review");
    let d = t.join("9001-x");
    tick_review(&d).unwrap();
    assert!(!d.join("tasks.md").exists());
    put(
        &d,
        "tasks.md",
        "notes\n- [ ] T01 one\n- [ ] GM review (x)\n",
    );
    tick_review(&d).unwrap();
    assert_eq!(
        std::fs::read_to_string(d.join("tasks.md")).unwrap(),
        "notes\n- [ ] T01 one\n- [x] GM review (x)\n"
    );
}
