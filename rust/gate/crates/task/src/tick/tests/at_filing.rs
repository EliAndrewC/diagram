// 477 T588: a tick whose commit `land --tick` files onto `staging` writes the box alone; the archive move is the filing's.

use super::super::{tick, ARCHIVED_AT_FILING};
use crate::tests::{ask, env_of, repo, root_of};

// The environment word set, T01's tick finishes its section yet nothing moves: no tasks-done.md or plan-done.md is written, and
// tasks.md holds the ticked box where it stood.
#[test]
fn a_tick_filed_onto_staging_leaves_its_archive_to_the_filing() {
    let dir = repo("at-filing");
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
