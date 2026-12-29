// The light builders' trees: a task whose tags say it compiles nothing takes one, by a count of its own, whatever the Rust set
// holds; no Rust task ever does; and at a light count of 0 no light tree is handed out, and such a task takes a Rust one.

use karo_gate_core::ci::fixtures::task_files;
use karo_text::builder_pool;

use super::{env, layout_world, pool_of, words};
use crate::builder_tree::{pool, run};

const TASKS: &str = "# Tasks\n\n- [ ] T01 [kind: local/tooling] code\n- [ ] T02 [kind: docs/tooling] a guide\n- [ ] T03 [kind: docs/tooling] another\n- [ ] T04 [kind: local/tooling] more code\n";

// Asserts BUILDER_TREES_FROM_POOL.made_by_pool.
// Asserts MEASURED_MAX_BUILDERS.light_counted_apart.
#[test]
fn a_light_task_takes_a_light_tree_by_its_own_count_and_a_rust_task_never_does() {
    let (dir, root) = layout_world("pool-light");
    let mut e = env(&dir);
    (e.cap, e.builders, e.lights) = (1, 1, 1);
    task_files(
        &pool(&root)
            .unwrap()
            .clone
            .join("specs/open/features/9001-x"),
        TASKS,
    );
    let at = |name: &str| dir.join("repo/.worktrees").join(name);
    let take = |t: &str, e: &crate::builder_tree::Env| run(&words(&["take", t, "9001"]), &root, e);
    let free = |t: &str| run(&words(&["release", t, "9001"]), &root, &e);
    let handed = |r: &karo_gate_core::Reply, name: &str| {
        assert_eq!(r.code, 0, "{}", r.stderr);
        assert_eq!(r.stdout, format!("{}\n", at(name).display()));
    };
    // the Rust set full: the docs task gets a light tree, said to hold no cache
    handed(&take("T01", &e), "b1");
    let light = take("T02", &e);
    handed(&light, "light1");
    assert!(
        light
            .stderr
            .contains("is NEW and held by 9001 T02: a LIGHT tree: no build cache"),
        "{}",
        light.stderr
    );
    // the light count reached: the next docs task is refused by it, naming its holder; code by the Rust count, which the light
    // tree is no place of
    let full = take("T03", &e);
    assert_eq!(full.code, 2);
    assert!(
        full.stderr
            .contains("1 light builders' trees are held (9001 T02), at or past their count of 1"),
        "{}",
        full.stderr
    );
    let code = take("T04", &e);
    assert!(
        code.stderr
            .contains("1 builders' trees are held, at or past the builder count of 1")
            && !code.stderr.contains("light1"),
        "{}",
        code.stderr
    );
    // the light tree freed: no Rust task takes it, the next light one does
    assert!(free("T02").stdout.contains("light1 is free"));
    assert_eq!(take("T04", &e).code, 2);
    let again = take("T03", &e);
    handed(&again, "light1");
    assert!(
        again.stderr.contains("a LIGHT tree: no build cache"),
        "{}",
        again.stderr
    );
    // a Rust tree freed goes to code
    free("T01");
    handed(&take("T04", &e), "b1");
    // at a light count of 0 a docs task is a Rust builder's, and the free light tree is never handed out
    free("T03");
    free("T04");
    e.lights = 0;
    handed(&take("T02", &e), "b1");
    assert_eq!(pool_of(&root).iter().filter(|t| t.light()).count(), 1);
    assert_eq!(take("T03", &e).code, 2);
    assert_eq!(builder_pool::LIGHT, 2);
}

// The handout's count leaves the light builders out; `make builder-next`'s line is `task_brief`'s `tree_tests/in_flight.rs`.
// Asserts MEASURED_MAX_BUILDERS.light_counted_apart.
#[test]
fn the_take_s_count_leaves_the_light_trees_out() {
    let (dir, root) = layout_world("pool-light-count");
    let common = super::common_of(&root);
    let tree = |name: &str, task: &str| builder_pool::Tree {
        tree: dir.join("repo/.worktrees").join(name),
        feature: "9001".to_owned(),
        tasks: vec![task.to_owned()],
        since: "2026-11-26T12:00:00Z".to_owned(),
    };
    let trees = [tree("b1", "T01"), tree("light1", "T02")];
    let held = crate::builder_tree::count::held(&common, &dir.join("proc"), &trees);
    assert_eq!(
        held.iter().map(|t| t.holder()).collect::<Vec<_>>(),
        ["9001 T01"]
    );
}
