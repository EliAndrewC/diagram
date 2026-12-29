// The lock a hand-in and a filing share.

use karo_gate_core::ci::fixtures::scratch;

use super::{hold, LOCK};
use crate::held::inited;

// A lock that cannot be opened is an error naming its file.
#[test]
fn an_unopenable_lock_is_an_error() {
    let (_dir, tree) = inited("task-in-flight-errors");
    assert!(hold(&tree).unwrap().is_some());
    std::fs::remove_file(tree.join(".git").join(LOCK)).unwrap();
    std::fs::create_dir_all(tree.join(".git").join(LOCK)).unwrap();
    let held = hold(&tree).expect_err("refused");
    assert!(held.contains(LOCK), "{held}");
}

// Outside git there is no lock, and nothing to wait for.
#[test]
fn outside_git_there_is_no_lock() {
    let dir = scratch("task-in-flight-no-git");
    assert!(hold(dir.path()).unwrap().is_none());
}
