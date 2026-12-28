// An eject writes no list of tasks: a task that was ticked as a line of one stays ticked.
// PROCESS: TASK_IS_ITS_OWN_FILE.no_list_in_open

use super::super::eject;
use super::{World, NOW, TASKS_MD};

// Would catch: a list of tasks put back into an open feature by an eject. A task that was ticked as a line of a list stays ticked, the
// list's text as the tip has it, and the eject names it as `ticked`.
// Asserts TASK_TICK_BRANCH.eject_unticks.
// Asserts RED_CHANGE_TAKEN_OFF_STAGING.record_stays.
// Asserts TASK_IS_ITS_OWN_FILE.no_list_in_open.
#[test]
fn a_task_ticked_as_a_line_of_a_list_stays_ticked_and_no_list_is_written() {
    const DONE: &str = "specs/open/features/451-x/tasks-done.md";
    let w = World::new("eject-untick-line", &[(TASKS_MD, "- [ ] T2 c\n")]);
    let change = w.on_staging("451 T2: c", &[("rust/c.rs", "fn c() {}\n")]);
    w.on_staging("451 T2 ticked", &[(TASKS_MD, ""), (DONE, "- [x] T2 c\n")]);
    assert!(eject(&w.tree, NOW, &w.ejection(&change)).is_ok());
    let revert = w.staging();
    assert_eq!(w.at(&revert, "rust/c.rs"), None);
    assert_eq!(w.at(&revert, TASKS_MD), None);
    assert_eq!(w.at(&revert, DONE).as_deref(), Some("- [x] T2 c\n"));
    assert_eq!(w.log()[1]["unticked"], "");
    assert_eq!(w.log()[1]["ticked"], "T2");
}
