// An open copy of a ticked task goes from tasks.md; one that could lose work stops, the files as they were.

use std::path::Path;

use l7r_os::tempdir::TempDir;

use super::super::super::super::tests::has;
use super::taken_out;

const DONE: &str = "# x\n\n- [x] T01 one\n      research: rendering\n      verify: DONE.\n- [x] T04 four Withdrawn 2026-12-24: a duplicate\n";

// A feature directory of tasks.md, holding `boxes`, and tasks-done.md.
fn feature(tag: &str, boxes: &str) -> TempDir {
    let dir = TempDir::new(tag);
    let tasks = format!("# Tasks\n\n{boxes}");
    for (rel, text) in [("tasks.md", &*tasks), ("tasks-done.md", DONE)] {
        std::fs::write(dir.path().join(rel), text).unwrap();
    }
    dir
}

fn read(d: &Path, rel: &str) -> String {
    std::fs::read_to_string(d.join(rel)).unwrap()
}

// Asserts TASK_TICK_BRANCH.tick_in_hand_in.
#[test]
fn an_open_copy_goes_with_its_lines_and_every_other_task_stands() {
    let boxes = "- [ ] T01 one\n      research: rendering\n- [ ] T02 two\n      research: rendering\n- [ ] T04 four\n- [ ] T05 five\n";
    let dir = feature("open-copy", boxes);
    let d = dir.path();
    let said = taken_out(d, "T01").unwrap();
    let want =
        "hand-in: T01 stood ticked, and open in tasks.md too - the open copy was taken out\n";
    assert_eq!(said, want);
    let left =
        "# Tasks\n\n- [ ] T02 two\n      research: rendering\n- [ ] T04 four\n- [ ] T05 five\n";
    assert_eq!(read(d, "tasks.md"), left);
    // a withdrawal's open copy goes too
    has(&taken_out(d, "T04").unwrap(), "open in tasks.md too");
    let tasks = read(d, "tasks.md");
    has(&tasks, "- [ ] T05 five");
    assert!(!tasks.contains("T04"), "{tasks}");
    // an id that stands open alone, and one ticked alone, are left as they are
    for task in ["T02", "T01"] {
        assert_eq!(taken_out(d, task).unwrap(), "");
    }
    assert_eq!(read(d, "tasks.md"), tasks);
    assert_eq!(read(d, "tasks-done.md"), DONE);
}

// Asserts TASK_TICK_BRANCH.tick_in_hand_in.
#[test]
fn a_copy_goes_whichever_way_its_id_is_written_and_a_tasks_md_absent_is_nothing_to_do() {
    let dir = TempDir::new("open-copy-plain");
    let d = dir.path();
    std::fs::write(d.join("tasks-done.md"), DONE).unwrap();
    assert_eq!(taken_out(d, "T01").unwrap(), "");
    assert!(!d.join("tasks.md").exists());
    std::fs::write(
        d.join("tasks.md"),
        "# Tasks\n\n- [ ] T1 one\n- [ ] T5 five\n",
    )
    .unwrap();
    has(&taken_out(d, "T01").unwrap(), "open in tasks.md too");
    assert_eq!(read(d, "tasks.md"), "# Tasks\n\n- [ ] T5 five\n");
}

// Asserts TASK_TICK_BRANCH.tick_in_hand_in.
#[test]
fn a_copy_with_other_words_or_a_finding_of_its_own_stops() {
    for (held, why) in [
        ("- [ ] T01 another task\n", "its words are not the ticked copy's"),
        (
            "- [ ] T01 one\n      folded in: a late finding\n",
            "would be lost - file it as a task of its own, then take the open copy out: folded in: a late finding",
        ),
    ] {
        let dir = feature("open-copy-stops", held);
        let said = taken_out(dir.path(), "T01").unwrap_err();
        has(&said, "T01 stands ticked, and open in tasks.md too");
        has(&said, why);
        assert_eq!(read(dir.path(), "tasks.md"), format!("# Tasks\n\n{held}"));
    }
}
