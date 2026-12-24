// The verbs, dispatched.

use l7r_gate_task_base::testkit::{held_repo, root_of};
use l7r_gate_task_tree::world::into_layout;

#[test]
fn the_binary_s_three_verbs_are_dispatched() {
    let dir = held_repo("dispatch");
    // the pool's verb asks its coordinator's tree, so the scratch repository is put into the pool's layout
    let root = into_layout(&root_of(&dir));
    assert!(crate::cli("tick", &[], &root)
        .stderr
        .starts_with("usage: tick-task.py"));
    assert!(crate::cli("task-start", &[], &root)
        .stderr
        .starts_with("usage: task_start.py"));
    assert!(crate::cli("task-unstart", &[], &root)
        .stderr
        .starts_with("usage: make task-unstart"));
    assert!(crate::cli("task-withdraw", &[], &root)
        .stderr
        .starts_with("usage: make task-withdraw"));
    assert!(crate::cli("phase-read", &[], &root)
        .stderr
        .starts_with("usage: phase_sources.py"));
    assert!(crate::cli("builder-done", &[], &root)
        .stderr
        .starts_with("usage: make builder-done"));
    let queue = crate::cli("queue-add", &[], &root);
    assert!(queue.stderr.starts_with("queue-add: refused - "));
}
