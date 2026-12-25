// A task's type: read by the signs of its line, or as it is given, and where one is owed.

use super::*;
use l7r_base::tempdir::TempDir;

#[test]
fn a_type_is_read_by_the_signs_of_a_line_and_as_it_is_given() {
    // Asserts TASK_IS_ITS_OWN_FILE.type_owed.
    assert_eq!(of("- [ ] T1 [perf] a hook that is slow"), "Hook, Speed-up");
    assert_eq!(of("- [ ] T1 words"), "");
    // in any case and with any space, each once
    assert_eq!(
        named(" speed-up,rule text , Speed-up").unwrap(),
        "Speed-up, Rule text"
    );
    assert_eq!(
        named("Hook, Other").unwrap_err(),
        format!("`Other` is no type of work: {}", all())
    );
    for none in ["", " , "] {
        assert_eq!(named(none).unwrap_err(), format!("no `type`: {}", all()));
    }
    assert!(all().starts_with("one or more of Hook, Lane, "));
}

// Would catch: a type asked of a file before the move, or of a finished feature's; or none asked of a standalone task after it.
#[test]
fn a_type_is_owed_by_the_open_tasks_of_the_new_layout_alone() {
    // Asserts TASK_IS_ITS_OWN_FILE.type_owed.
    let d = TempDir::new("work-type");
    let at = At::Tree(&d);
    let home = "specs/open/standalone-tasks";
    std::fs::create_dir_all(d.join("specs/498-x")).unwrap();
    let owed = |dirs: [&str; 4]| dirs.map(|dir| owed_at(at, dir).unwrap());
    let dirs = [
        "specs/498-x/tasks",
        home,
        "specs/open/features/499-y/tasks",
        "specs/closed/features/1-z/tasks",
    ];
    assert_eq!(owed(dirs), [false, false, true, false]);
    std::fs::create_dir_all(d.join("specs/closed/features/1-z")).unwrap();
    assert_eq!(owed(dirs), [false, true, true, false]);
    assert!(owed_at(At::Rev(&d, "none"), home).is_err());
}
