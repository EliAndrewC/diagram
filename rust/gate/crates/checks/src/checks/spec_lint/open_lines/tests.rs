// Check 14, asked through the whole lint.

use karo_gate_core::ci::fixtures::{put, task_files};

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

// Catches the section of an open task left in the plan, where no builder and no review is shown it: it is named with its line, in plan.md
// and in a part of it; the section of a finished task, a repair's, is not.
// Asserts TASK_IS_ITS_OWN_FILE.line_not_read.
#[test]
fn check_14_an_open_task_s_section_in_the_plan() {
    use karo_records::features::archive::plan_parts::{END, MARK};
    let root = crate::checks::scratch("spec-lint-open-section");
    let dir = root.join("specs/open/features/9001-x");
    task_files(&dir, "- [x] T01 a\n- [ ] T02 b\n- [ ] T03 c\n");
    let plan = format!(
        "# P\n\n{MARK}\n- `plan/01-t02-to-t02.md`\n{END}\n\n### T01 repair r5 (why)\n\nx\n\n### T03 (c)\n\ny\n"
    );
    put(&dir, "spec.md", "# A\n");
    put(&dir, "plan.md", &plan);
    put(
        &dir,
        "plan/01-t02-to-t02.md",
        "<!-- Part 1 -->\n\n### T02 (b)\n\nz\n",
    );
    let found = lint(&dir, &root);
    let named: Vec<&String> = found
        .iter()
        .filter(|f| f.contains("stands where no tool reads it"))
        .collect();
    assert_eq!(named.len(), 2, "{found:?}");
    assert!(named[0].contains("plan.md:11: the plan section of T03"));
    assert!(named[1].contains("plan/01-t02-to-t02.md:3: the plan section of T02"));
}
