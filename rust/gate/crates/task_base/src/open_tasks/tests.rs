// The whole open tasks read and written back over parts.

use super::*;
use crate::testkit::rolled;
use l7r_gate_core::ci::fixtures::put;

const WHOLE: &str = "# Tasks\n\n## Tasks\n\n- [ ] T01 one\n      research: rendering\n- [ ] T02 two\n      research: rendering\n- [ ] T03 three\n      research: rendering\n- [ ] T04 four\n      research: rendering\n- [ ] GM review (make gm-reviewed F=9001) [lands-open]\n";

#[test]
fn a_tasks_md_not_split_is_read_and_written_whole() {
    let t = l7r_base::tempdir::TempDir::new("open-tasks-flat");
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

#[test]
fn an_edit_of_the_whole_goes_back_to_the_file_each_line_stood_in() {
    let t = l7r_base::tempdir::TempDir::new("open-tasks-split");
    let d = t.join("9001-x");
    rolled(&d);
    assert_eq!(read(&d).unwrap(), WHOLE);
    // T02 ticked in part 1, a box filed before the GM's after the list, T03's block grown in part 2
    let new = WHOLE
        .replace("- [ ] T02", "- [x] T02")
        .replace("- [ ] GM review", "- [ ] T01a late\n- [ ] GM review")
        .replace("- [ ] T03 three\n", "- [ ] T03 three\n      a note\n");
    write(&d, &new).unwrap();
    assert_eq!(read(&d).unwrap(), new);
    let one = std::fs::read_to_string(d.join("tasks/01-t01-to-t02.md")).unwrap();
    let ok = one.starts_with("<!-- Part 1") && one.contains("- [x] T02 two\n");
    assert!(ok, "{one}");
    let two = std::fs::read_to_string(d.join("tasks/02-t03.md")).unwrap();
    let ok = two.ends_with("- [ ] T03 three\n      a note\n      research: rendering\n");
    assert!(ok, "{two}");
    let open = std::fs::read_to_string(d.join("tasks.md")).unwrap();
    assert!(open.contains("- [ ] T01a late\n- [ ] GM review"), "{open}");
}

#[test]
fn a_part_whose_tasks_all_went_is_dropped() {
    let _outside = l7r_base::testkit::git::elsewhere();
    let t = l7r_base::tempdir::TempDir::new("open-tasks-gone");
    let d = t.join("9001-x");
    rolled(&d);
    let new = WHOLE.replace("- [ ] T03 three\n      research: rendering\n", "");
    write(&d, &new).unwrap();
    assert_eq!(read(&d).unwrap(), new);
    assert!(!d.join("tasks/02-t03.md").exists());
    assert_eq!(opening("no part\n"), "");
    assert_eq!(anchor("prose only\n", "x"), None);
}
