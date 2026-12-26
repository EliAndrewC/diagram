// The landing's open-tasks reader over a tasks.md and the tasks that are files.

use l7r_gate_core::ci::fixtures::put;
use l7r_os::tempdir::TempDir;

// The landing's open-tasks reader reads tasks.md as it stands, then a line for each task that is a file of its own.
#[test]
fn the_open_tasks_are_read_from_tasks_md_and_from_their_files() {
    let t = TempDir::new("land-tasks-read");
    let d = t.join("specs/open/features/999-x");
    put(&d, "tasks.md", "# Tasks\n\n- [ ] T02 two\n");
    assert_eq!(
        super::super::tasks_read(&d).unwrap(),
        "# Tasks\n\n- [ ] T02 two\n"
    );
    // and a task that is a file of its own (498 T07)
    put(
        &d,
        "tasks/F999.T03.md",
        "---\nid: F999.T03\ntitle: three\ntype: Lane\n---\n",
    );
    assert_eq!(
        super::super::tasks_read(&d).unwrap(),
        "# Tasks\n\n- [ ] T02 two\n- [ ] T03 [touches: none] three\n"
    );
}

// The standalone tasks' home has no tasks.md: catches its open tasks refused as a list that cannot be read, which would fail the landing
// its own started task holds.
#[test]
fn the_standalone_home_s_open_tasks_are_read_from_their_files() {
    let t = TempDir::new("land-tasks-standalone");
    let d = t.join("specs/open/standalone-tasks");
    put(&d, "S3.md", "---\nid: S3\ntitle: three\ntype: Lane\n---\n");
    let open = super::super::tasks_read(&d).unwrap();
    assert_eq!(open.trim(), "- [ ] S3 [touches: none] three");
    // a feature's directory with none is still an error
    assert!(super::super::tasks_read(&t.join("specs/open/features/999-x")).is_err());
}
