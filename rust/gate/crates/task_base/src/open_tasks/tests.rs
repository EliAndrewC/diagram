// A feature's tasks.md read and written back.

use super::*;
use l7r_gate_core::ci::fixtures::put;

#[test]
fn a_tasks_md_is_read_and_written_whole() {
    let t = l7r_os::tempdir::TempDir::new("open-tasks-flat");
    let d = t.join("9001-x");
    put(&d, "tasks.md", "- [ ] T01 one\n");
    assert_eq!(read(&d).unwrap(), "- [ ] T01 one\n");
    write(&d, "- [x] T01 one\n").unwrap();
    assert_eq!(
        std::fs::read_to_string(d.join("tasks.md")).unwrap(),
        "- [x] T01 one\n"
    );
    assert!(read(&t.join("none")).is_err());
}
