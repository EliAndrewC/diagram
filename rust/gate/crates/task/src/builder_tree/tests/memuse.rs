//! NO NEW TREE PAST THE CONTAINERS' MEMORY LINE (470 T25): a fixture cgroup whose anon + kernel is past
//! `l7r_shared::memuse::REFUSE_FRAC` of its `memory.max` refuses a new tree and hands back a tree the task already holds; a fresh
//! sample's shared figure is read over the own one; under the line, uncapped or unread, the handout stands.

use super::{env, words, world};
use crate::builder_tree::run;

fn put(path: &std::path::Path, text: &str) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

const GIB: u64 = 1 << 30;

#[test]
fn a_new_tree_is_refused_past_the_memory_line_and_a_held_one_handed_back() {
    let (dir, root) = world("pool-memuse");
    let mut e = env(&dir);
    // room for three tasks' trees
    e.cap = 3;
    // 5.5 GiB of anon + kernel (the page cache's 4 GiB not counted) under 0.6 of 10 GiB: handed out
    put(
        &e.cgroup.join("memory.stat"),
        &format!("anon {}\nfile {}\nkernel {}\n", 5 * GIB, 4 * GIB, GIB / 2),
    );
    put(&e.cgroup.join("memory.max"), &format!("{}\n", 10 * GIB));
    let first = run(&words(&["take", "T01", "9001-x"]), &root, &e);
    assert_eq!(first.code, 0, "{}", first.stderr);
    put(
        &e.cgroup.join("memory.stat"),
        &format!("anon {}\nkernel {}\n", 6 * GIB, GIB),
    );
    // the tree T01 holds comes back whatever the reading
    let again = run(&words(&["take", "T01", "9001-x"]), &root, &e);
    assert_eq!(again.code, 0, "{}", again.stderr);
    // a task holding none is refused, the figures and the wait said
    let none = run(&words(&["take", "T02", "9001-x"]), &root, &e);
    assert_eq!(none.code, 2);
    assert_eq!(none.stderr, "builder-tree: refused - no tree handed out: memory in use is 7.00 of 10.00 GiB (anon + kernel, this container's own - no fresh sample of the containers' shared cap), past 0.6 of the cap (6.00 GiB); a builder's compile adds up to 2.54 GiB, and at 9.3 GB in use memguard killed the tier runner (2026-12-02 about 01:40Z, 470 T25)\nbuilder-tree: wait for a running compile to end and ask again (make sampler shows the reading each sample, `mem_use`)\n");
    // a fresh sample's shared figure is read over the own one: under the line, handed out
    let samples = root.join(".git/l7r-events/samples/mem-samples.jsonl");
    put(
        &samples,
        &format!(
            "{{\"shared\":{{\"used\":{},\"max\":{}}}}}\n",
            3 * GIB,
            10 * GIB
        ),
    );
    let shared = run(&words(&["take", "T02", "9001-x"]), &root, &e);
    assert_eq!(shared.code, 0, "{}", shared.stderr);
    // and over it, refused, the shared cap named
    put(
        &samples,
        &format!(
            "{{\"shared\":{{\"used\":{},\"max\":{}}}}}\n",
            8 * GIB,
            10 * GIB
        ),
    );
    let over = run(&words(&["take", "T03", "9001-x"]), &root, &e);
    assert_eq!(over.code, 2);
    assert!(
        over.stderr.starts_with("builder-tree: refused - no tree handed out: memory in use is 8.00 of 10.00 GiB (anon + kernel, the containers' shared cap as the sampler read it), past 0.6"),
        "{}",
        over.stderr
    );
    // no cap and no sample: no reading, handed out
    std::fs::remove_file(&samples).unwrap();
    put(&e.cgroup.join("memory.max"), "max\n");
    let free = run(&words(&["take", "T03", "9001-x"]), &root, &e);
    assert_eq!(free.code, 0, "{}", free.stderr);
}
