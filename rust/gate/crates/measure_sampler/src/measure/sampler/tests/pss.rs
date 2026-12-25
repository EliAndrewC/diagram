// Each held tree's memory: the PSS of the processes whose working directory is in a held tree, summed by its holder.

use std::os::unix::fs::symlink;

use serde_json::json;

use super::{put, world};
use crate::measure::sampler::{pss, sample};

// A process `pid` of the fixture `/proc` working in `cwd`, its `smaps_rollup` `rollup` where one is given.
fn process(proc: &std::path::Path, pid: &str, cwd: &std::path::Path, rollup: Option<&str>) {
    std::fs::create_dir_all(proc.join(pid)).unwrap();
    symlink(cwd, proc.join(pid).join("cwd")).unwrap();
    if let Some(text) = rollup {
        put(&proc.join(pid).join("smaps_rollup"), text);
    }
}

// Asserts BUILDER_MEMORY_WARNED.tree_sum_judged.
#[test]
fn a_tree_s_memory_is_the_pss_of_the_processes_working_in_it_by_its_holder() {
    let (dir, env) = world("pss");
    let rollup = |kb: u64| {
        format!("55-66 ---p 00000000 00:00 0 [rollup]\nRss: 9 kB\nPss: {kb} kB\nSwapPss: 7 kB\n")
    };
    // two of b1's (one under it), one of b3, one of the light tree's: each counted
    process(&env.proc, "21", &dir.join("b1"), Some(&rollup(100)));
    process(
        &env.proc,
        "22",
        &dir.join("b1/rust/gate"),
        Some(&rollup(50)),
    );
    process(&env.proc, "23", &dir.join("b3"), Some(&rollup(10)));
    process(&env.proc, "24", &dir.join("light1"), Some(&rollup(1)));
    // a tree whose name opens with a held one's, the free tree, outside every tree, a rollup gone, one with no Pss line: none counted
    process(&env.proc, "31", &dir.join("b10"), Some(&rollup(1000)));
    process(&env.proc, "32", &dir.join("b2"), Some(&rollup(1000)));
    process(&env.proc, "33", &dir.join("elsewhere"), Some(&rollup(1000)));
    process(&env.proc, "34", &dir.join("b3"), None);
    process(&env.proc, "35", &dir.join("b3"), Some("SwapPss: 7 kB\n"));
    let row = sample(&env, 0);
    assert_eq!(
        row["tree_pss"],
        json!({"451 T274": 150 * 1024, "451 T1,T2": 10 * 1024, "451 T9": 1024})
    );
    // the light tree's memory is read, though it is no builder of the count `held` names
    assert_eq!(row["held"], json!(["451 T274", "451 T1,T2"]));
}

// Asserts BUILDER_MEMORY_WARNED.tree_sum_judged.
#[test]
fn nothing_is_read_where_no_tree_is_held_and_a_tree_with_no_process_is_left_out() {
    let (dir, env) = world("pss-none");
    assert!(pss::of(&env.proc, &[]).is_empty());
    // no process works in a tree: the sample holds no `tree_pss`
    assert!(sample(&env, 0).get("tree_pss").is_none());
    let _ = dir;
}
