// An open copy of a ticked task goes from tasks.md and its parts; one that could lose work stops, the files as they were.

use std::path::Path;

use l7r_base::tempdir::TempDir;
use l7r_records::features::archive::tasks_parts::{END, MARK};

use super::super::super::super::tests::has;
use super::taken_out;

const PART: &str = "tasks/01-t01-to-t02.md";
const DONE: &str = "# x\n\n- [x] T01 one\n      research: rendering\n      verify: DONE.\n- [x] T04 four Withdrawn 2026-12-24: a duplicate\n";

// A feature directory of tasks.md, one part it lists and tasks-done.md.
fn feature(tag: &str, part: &str, tail: &str) -> TempDir {
    let dir = TempDir::new(tag);
    std::fs::create_dir_all(dir.path().join("tasks")).unwrap();
    let tasks = format!("# Tasks\n\n{MARK}\n\n- `{PART}`\n\n{END}\n\n{tail}");
    for (rel, text) in [("tasks.md", &*tasks), (PART, part), ("tasks-done.md", DONE)] {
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
    let part = "# part\n\n- [ ] T01 one\n      research: rendering\n- [ ] T02 two\n      research: rendering\n";
    let dir = feature("open-copy-part", part, "- [ ] T04 four\n- [ ] T05 five\n");
    let d = dir.path();
    let said = taken_out(d, "T01").unwrap();
    let want = format!(
        "hand-in: T01 stood ticked, and open in {PART} too - the open copy was taken out\n"
    );
    assert_eq!(said, want);
    let left = "# part\n\n- [ ] T02 two\n      research: rendering\n";
    assert_eq!(read(d, PART), left);
    // a withdrawal's open copy goes too, here from tasks.md
    has(&taken_out(d, "T04").unwrap(), "open in tasks.md too");
    let tasks = read(d, "tasks.md");
    has(&tasks, "- [ ] T05 five");
    assert!(!tasks.contains("T04"), "{tasks}");
    // an id that stands open alone, and one ticked alone, are left as they are
    for task in ["T02", "T01"] {
        assert_eq!(taken_out(d, task).unwrap(), "");
    }
    assert_eq!(
        (read(d, PART), read(d, "tasks.md")),
        (left.to_owned(), tasks)
    );
    assert_eq!(read(d, "tasks-done.md"), DONE);
}

// Asserts TASK_TICK_BRANCH.tick_in_hand_in.
#[test]
fn a_part_left_with_no_box_goes_with_its_line_of_the_list() {
    let dir = feature("open-copy-emptied", "- [ ] T01 one\n", "- [ ] T05 five\n");
    let d = dir.path();
    has(&taken_out(d, "T01").unwrap(), PART);
    assert!(!d.join(PART).exists());
    let tasks = read(d, "tasks.md");
    has(&tasks, "- [ ] T05 five");
    assert!(!tasks.contains(PART), "{tasks}");
}

// Asserts TASK_TICK_BRANCH.tick_in_hand_in.
#[test]
fn a_tasks_md_with_no_parts_loses_its_copy_and_one_absent_is_nothing_to_do() {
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
        let dir = feature("open-copy-stops", held, "- [ ] T05 five\n");
        let said = taken_out(dir.path(), "T01").unwrap_err();
        has(&said, &format!("T01 stands ticked, and open in {PART} too"));
        has(&said, why);
        assert_eq!(read(dir.path(), PART), held);
    }
}
