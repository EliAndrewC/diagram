// A free tree that a launched builder still works in is not handed out. A builder whose task was withdrawn can live on in its freed
// tree for some minutes, and a second one launched there would be refused for it each time.

use std::path::Path;

use l7r_gate_core::ci::fixtures::put;

use super::{common_of, env, layout_world, pool_of, words};
use crate::builder_tree::{pool, run};

// Process `pid` living under `proc`, its environment carrying the runner's marker `marker`.
fn living(proc: &Path, pid: u32, marker: &str) {
    let dir = proc.join(pid.to_string());
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(
        dir.join("stat"),
        format!("{pid} (claude) S 1 {pid} {pid} 0 -1\n"),
    )
    .unwrap();
    let env = format!("HOME=/h\0{}={marker}\0", l7r_lane_facts::agent::ENV);
    std::fs::write(dir.join("environ"), env).unwrap();
}

// The runner's launch record under `common` naming one launch of `pid` with `marker` into `tree`.
fn launched(common: &Path, tree: &Path, pid: u32, marker: &str) {
    let file = l7r_lane_facts::launched::path(common);
    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
    let line = serde_json::json!({"utc": "2026-12-17T03:40:00Z", "tree": tree.to_string_lossy(), "pid": pid, "marker": marker, "agent_log": "/a/out.txt"});
    std::fs::write(file, format!("{line}\n")).unwrap();
}

#[test]
fn a_free_tree_a_launched_builder_still_works_in_is_passed_over() {
    let (dir, root) = layout_world("pool-launched");
    let e = env(&dir);
    let b1 = dir.join("repo/.worktrees/b1");
    assert_eq!(run(&words(&["take", "T01", "9001-x"]), &root, &e).code, 0);
    assert_eq!(
        run(&words(&["release", "T01", "9001-x"]), &root, &e).code,
        0
    );
    // its builder, launched by the runner, still lives in the freed tree
    launched(&common_of(&root), &b1, 4242, "run-9001-T01");
    living(&e.proc, 4242, "run-9001-T01");
    let refused = run(&words(&["take", "T02", "9001-x"]), &root, &e);
    assert_eq!(refused.code, 2, "{}", refused.stdout);
    assert!(refused.stderr.contains(&format!("builder-tree: {} is free but the runner's builder pid 4242 (run-9001-T01, launched 2026-12-17T03:40:00Z) still works there - passed over (477 T693)", b1.display())), "{}", refused.stderr);
    assert!(refused.stderr.contains("builder-tree: refused - no tree handed out: each free tree's launched builder still lives; the next sweep asks again once it ends (a new cold tree is not made while a warm one waits)"), "{}", refused.stderr);
    // no cold tree made over it, b1 still free
    assert_eq!(pool_of(&root).len(), 1);
    assert!(pool_of(&root)[0].free());
    // its builder ended: handed out
    std::fs::remove_dir_all(e.proc.join("4242")).unwrap();
    let taken = run(&words(&["take", "T02", "9001-x"]), &root, &e);
    assert_eq!(
        (taken.code, taken.stdout.clone()),
        (0, format!("{}\n", b1.display())),
        "{}",
        taken.stderr
    );
}

// A light tree has no cache to wait for: a busy one is passed over and another is made, within the light count.
#[test]
fn a_busy_light_tree_does_not_hold_back_a_new_one() {
    let (dir, root) = layout_world("pool-launched-light");
    let mut e = env(&dir);
    e.lights = 2;
    let tasks = "# Tasks\n\n- [ ] T02 [kind: docs/tooling] a guide\n- [ ] T03 [kind: docs/tooling] another\n";
    put(&pool(&root).unwrap().clone, "specs/9001-x/tasks.md", tasks);
    let light1 = dir.join("repo/.worktrees/light1");
    assert_eq!(run(&words(&["take", "T02", "9001"]), &root, &e).code, 0);
    assert_eq!(run(&words(&["release", "T02", "9001"]), &root, &e).code, 0);
    launched(&common_of(&root), &light1, 4242, "run-9001-T02");
    living(&e.proc, 4242, "run-9001-T02");
    let taken = run(&words(&["take", "T03", "9001"]), &root, &e);
    let light2 = dir.join("repo/.worktrees/light2");
    assert_eq!(
        (taken.code, taken.stdout),
        (0, format!("{}\n", light2.display())),
        "{}",
        taken.stderr
    );
    assert!(taken
        .stderr
        .contains("light1 is free but the runner's builder"));
}
