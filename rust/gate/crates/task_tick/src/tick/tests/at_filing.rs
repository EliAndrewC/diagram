// A tick whose commit `land --tick` files onto `staging` writes the box alone; the archive move is the filing's.

use super::super::{tick, ARCHIVED_AT_FILING};
use crate::ask::ask;
use crate::tests::{env_of, held_repo, root_of};

// The environment word set, T01's tick finishes its section yet nothing moves: no tasks-done.md or plan-done.md is written, and
// tasks.md holds the ticked box where it stood.
// Asserts TASK_TICK_BRANCH.tick_filed_to_staging.
#[test]
fn a_tick_filed_onto_staging_leaves_its_archive_to_the_filing() {
    let dir = held_repo("at-filing");
    let root = root_of(&dir);
    let d = root.join("specs/9001-x");
    let env = env_of(&[(ARCHIVED_AT_FILING, "1")]);
    let mut a = ask(&root, &d, "T01", "n");
    a.env = &env;
    let said = tick(&a, false, false);
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert!(!said.stdout.contains("archived"), "{}", said.stdout);
    assert!(!d.join("tasks-done.md").exists() && !d.join("plan-done.md").exists());
    let tasks = std::fs::read_to_string(d.join("tasks.md")).unwrap();
    assert!(tasks.contains("- [x] T01"), "{tasks}");
}

// The filing's archive step on a feature directory whose tasks.md cannot be read: each step that fails says so on the error stream,
// the open tasks' roll-over among them, and nothing moves.
// Asserts TASK_TICK_BRANCH.tick_filed_to_staging.
#[test]
fn the_archive_step_says_a_tasks_md_that_cannot_roll_over() {
    let dir = held_repo("at-filing-unreadable");
    let d = root_of(&dir).join("specs/9001-x");
    std::fs::remove_file(d.join("tasks.md")).unwrap();
    std::fs::create_dir(d.join("tasks.md")).unwrap();
    let (mut out, mut err) = (String::new(), String::new());
    assert!(!super::super::archived(
        &d,
        "file-staged",
        false,
        &mut out,
        &mut err
    ));
    let said = err.contains("file-staged: tasks.md could not roll over (477 T330): ");
    assert!(said, "{err}");
}
