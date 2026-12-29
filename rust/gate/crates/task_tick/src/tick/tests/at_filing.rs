// A tick whose commit `land --tick` files onto `staging` writes the box alone; the archive move is the filing's.

use karo_gate_core::ci::fixtures::task_files;
use std::path::Path;

use karo_gate_core::ci::fixtures::{git, put};

use super::super::{cli_with, tick, ARCHIVED_AT_FILING};
use crate::ask::ask;
use crate::tests::{env_of, held_repo, root_of, REASON};

// The environment word set, T01's tick finishes its section yet nothing moves: no tasks-done.md or plan-done.md is written, and
// the task's file is in `tasks/closed/`.
// Asserts TASK_TICK_BRANCH.tick_filed_to_staging.
#[test]
fn a_tick_filed_onto_staging_leaves_its_archive_to_the_filing() {
    let dir = held_repo("at-filing");
    let root = root_of(&dir);
    let d = root.join("specs/open/features/9001-x");
    let env = env_of(&[(ARCHIVED_AT_FILING, "1")]);
    let mut a = ask(&root, &d, "T01", "n");
    a.env = &env;
    let said = tick(&a, false, false);
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert!(!said.stdout.contains("archived"), "{}", said.stdout);
    assert!(!d.join("tasks-done.md").exists() && !d.join("plan-done.md").exists());
    assert!(d.join("tasks/closed/F9001.T01.md").is_file());
}

// The feature 9001 in the open folder, T02 its last open box and its report written.
fn shelved(root: &Path) {
    task_files(&root.join(OPEN), "- [x] T01 a\n- [ ] T02 b\n");
    put(root, &format!("{OPEN}/report.md"), "# r\n");
    git(root, &["add", "-A"]);
    git(root, &["commit", "-qm", "its last box"]);
}

const OPEN: &str = "specs/open/features/9001-x";
const CLOSED: &str = "specs/closed/features/9001-x";

// The tick that closes a feature moves its directory to the closed ones, unless a filing follows, whose move it is. A directory that
// cannot move leaves the box ticked and is said, exit 1.
// Asserts TASK_TICK_BRANCH.tick_filed_to_staging.
#[test]
fn the_tick_that_closes_a_feature_moves_it_to_the_closed_ones() {
    let ticked = |tag: &str, more: &[(&str, &str)], before: &dyn Fn(&Path)| {
        let dir = held_repo(tag);
        let root = root_of(&dir);
        shelved(&root);
        before(&root);
        let at = root.to_string_lossy().into_owned();
        let mut env = vec![("PLAN_REVIEW_OK", REASON), ("KARO_GATE_TREE", at.as_str())];
        env.extend_from_slice(more);
        let words = ["9001", "T02", "n"].map(str::to_owned);
        let said = cli_with(&words, &root, &env_of(&env));
        (dir, root, said)
    };
    let (_dir, root, said) = ticked("tick-shelved", &[], &|_| ());
    assert_eq!(said.code, 0, "{}", said.stderr);
    let moved = "tick: 9001-x is closed, so moved to specs/closed/features/\n";
    assert!(said.stdout.ends_with(moved), "{}", said.stdout);
    assert!(root.join(CLOSED).join("report.md").is_file());
    assert!(!root.join(OPEN).exists());

    let (_dir, root, said) = ticked("tick-shelved-filed", &[(ARCHIVED_AT_FILING, "1")], &|_| ());
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert!(root.join(OPEN).is_dir() && !root.join(CLOSED).exists());

    // a file stands where the folder of the closed ones would be made
    let blocked = |root: &Path| put(root, "specs/closed", "x\n");
    let (_dir, root, said) = ticked("tick-shelved-blocked", &[], &blocked);
    assert_eq!(said.code, 1, "{}", said.stdout);
    let why =
        "tick: T02 stands ticked; its feature's folder was not settled - specs/closed/features: ";
    assert!(said.stderr.contains(why), "{}", said.stderr);
    assert!(root.join(OPEN).is_dir());
}
