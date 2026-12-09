//! The whole open tasks read and written back over rolled-over parts (477 T330).

use super::*;
use l7r_gate_core::ci::fixtures::put;

/// A feature's tasks.md split by hand as the roll-over writes it: T01 and T02 in part 1, T03 in part 2, T04 and the GM's box after
/// the list - the literal lines `tasks_parts` writes, so the readers' red-first tests hold on the old code.
pub(crate) fn rolled(d: &Path) {
    put(d, "tasks.md", &format!("# Tasks\n\n## Tasks\n\n{MARK}\n- `tasks/01-t01-to-t02.md`\n- `tasks/02-t03.md`\n{END}\n\n- [ ] T04 four\n      research: rendering\n- [ ] GM review (make gm-reviewed F=9001) [lands-open]\n"));
    put(d, "tasks/01-t01-to-t02.md", "<!-- Part 1 of specs/9001-x/tasks.md, its open tasks, whole and in order (477 T330); tasks.md lists every part -->\n\n- [ ] T01 one\n      research: rendering\n- [ ] T02 two\n      research: rendering\n");
    put(d, "tasks/02-t03.md", "<!-- Part 2 of specs/9001-x/tasks.md, its open tasks, whole and in order (477 T330); tasks.md lists every part -->\n\n- [ ] T03 three\n      research: rendering\n");
}

const WHOLE: &str = "# Tasks\n\n## Tasks\n\n- [ ] T01 one\n      research: rendering\n- [ ] T02 two\n      research: rendering\n- [ ] T03 three\n      research: rendering\n- [ ] T04 four\n      research: rendering\n- [ ] GM review (make gm-reviewed F=9001) [lands-open]\n";

#[test]
fn a_tasks_md_not_split_is_read_and_written_whole() {
    let t = l7r_shared::tempdir::TempDir::new("open-tasks-flat");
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
    let t = l7r_shared::tempdir::TempDir::new("open-tasks-split");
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
    let t = l7r_shared::tempdir::TempDir::new("open-tasks-gone");
    let d = t.join("9001-x");
    rolled(&d);
    let new = WHOLE.replace("- [ ] T03 three\n      research: rendering\n", "");
    write(&d, &new).unwrap();
    assert_eq!(read(&d).unwrap(), new);
    assert!(!d.join("tasks/02-t03.md").exists());
    assert_eq!(opening("no part\n"), "");
    assert_eq!(anchor("prose only\n", "x"), None);
}
