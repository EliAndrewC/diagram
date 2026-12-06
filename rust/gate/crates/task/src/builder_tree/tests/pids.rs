//! NO NEW TREE PAST THE PROCESS SLOTS' HARD LINE (463 T108): a fixture cgroup at 1,600 of 2,048 tasks refuses a new tree, names
//! the command names holding the most threads, and hands back a tree the task already holds; under the line, unlimited or unread,
//! the handout stands.

use super::{env, layout_world, words};
use crate::builder_tree::run;

fn put(path: &std::path::Path, text: &str) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

#[test]
fn a_new_tree_is_refused_past_the_process_slots_hard_line_and_a_held_one_handed_back() {
    let (dir, root) = layout_world("pool-pids");
    let e = env(&dir);
    put(&e.cgroup.join("pids.current"), "1500\n");
    put(&e.cgroup.join("pids.max"), "2048\n");
    // 1500 is under 0.75 of 2048 (1536): handed out
    let first = run(&words(&["take", "T01", "9001-x"]), &root, &e);
    assert_eq!(first.code, 0, "{}", first.stderr);
    put(&e.cgroup.join("pids.current"), "1600\n");
    // the tree T01 holds comes back whatever the count
    let again = run(&words(&["take", "T01", "9001-x"]), &root, &e);
    assert_eq!(again.code, 0, "{}", again.stderr);
    // a task holding none is refused, the figures and the fix said; no process names read: unread
    let none = run(&words(&["take", "T02", "9001-x"]), &root, &e);
    assert_eq!(none.code, 2);
    assert_eq!(none.stderr, "builder-tree: refused - no tree handed out: the container's process slots are at 1600 of 2048 tasks (pids.current of pids.max), past 0.75 of the limit (1536); a builder's check run forks about 500 more, and at the limit every fork fails (2026-12-01 17:24Z, 463 T108)\nbuilder-tree: the most threads: unread\nbuilder-tree: wait for a running check or build to end and ask again (make sampler shows the count each sample), or end what holds them\n");
    put(&e.proc.join("7/comm"), "node\n");
    put(&e.proc.join("7/status"), "Threads:\t300\n");
    let named = run(&words(&["take", "T02", "9001-x"]), &root, &e);
    assert!(
        named
            .stderr
            .contains("builder-tree: the most threads: node 300 threads in 1\n"),
        "{}",
        named.stderr
    );
    // no limit: handed out
    put(&e.cgroup.join("pids.max"), "max\n");
    let free = run(&words(&["take", "T02", "9001-x"]), &root, &e);
    assert_eq!(free.code, 0, "{}", free.stderr);
}
