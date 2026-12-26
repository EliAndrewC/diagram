// Check 14, asked through the whole lint.

use l7r_gate_core::ci::fixtures::{put, task_files};

use super::super::lint;

// Catches an open task written on a line, which every reader leaves out, standing where nobody is told of it: it is named with its line; a
// ticked one, his box and a task's own file are not.
// Asserts TASK_IS_ITS_OWN_FILE.line_not_read.
#[test]
fn check_14_an_open_task_on_a_line() {
    let root = crate::checks::scratch("spec-lint-open-line");
    let dir = root.join("specs/open/features/9001-x");
    task_files(&dir, "- [ ] T03 c\n");
    let list = "# Tasks\n\n- [x] T01 a\n- [ ] T02 b\n- [x] GM review\n";
    put(&dir, "spec.md", "# A\n");
    put(&dir, "tasks.md", list);
    let found = lint(&dir, &root);
    let named: Vec<&String> = found
        .iter()
        .filter(|f| f.contains("which no tool reads"))
        .collect();
    assert_eq!(named.len(), 1, "{found:?}");
    assert!(named[0].contains("tasks.md:4: T02 is an open task on a line"));
}
