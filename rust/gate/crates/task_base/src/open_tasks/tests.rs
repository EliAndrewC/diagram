// The open tasks read as one text.

use super::*;
use karo_gate_core::ci::fixtures::put;

// Catches an open task's line in tasks.md read as a task, a task's file or the GM review line left out, and a feature with no tasks.md
// refused.
// Asserts TASK_IS_ITS_OWN_FILE.line_not_read.
#[test]
fn the_open_tasks_are_the_files_and_the_review_line() {
    let t = karo_os::tempdir::TempDir::new("open-tasks-whole");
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
