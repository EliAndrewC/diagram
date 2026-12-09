//! The landing's open-tasks reader over a tasks.md rolled over into parts (477 T330).

use l7r_gate_core::ci::fixtures::put;
use l7r_shared::tempdir::TempDir;

/// 477 T330: the landing's open-tasks reader reads a tasks.md rolled over into `tasks/` parts whole, a plain one as it stands.
#[test]
fn the_open_tasks_are_read_whole_from_a_rolled_over_tasks_md() {
    use l7r_shared::speckit::archive::tasks_parts::{END, MARK};
    let t = TempDir::new("land-tasks-read");
    let d = t.join("999-x");
    put(&d, "tasks.md", "# Tasks\n\n- [ ] T02 two\n");
    assert_eq!(
        super::super::tasks_read(&d).unwrap(),
        "# Tasks\n\n- [ ] T02 two\n"
    );
    put(
        &d,
        "tasks.md",
        &format!("# Tasks\n\n{MARK}\n- `tasks/01-t01.md`\n{END}\n\n- [ ] T02 two\n"),
    );
    put(&d, "tasks/01-t01.md", "<!-- Part 1 -->\n\n- [ ] T01 one\n");
    assert_eq!(
        super::super::tasks_read(&d).unwrap(),
        "# Tasks\n\n- [ ] T01 one\n- [ ] T02 two\n"
    );
}
