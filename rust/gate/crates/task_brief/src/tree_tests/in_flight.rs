// `make builder-next`'s count over the pool's trees: the light builders and the repairs' and fix-ups' (the lane's runners' and those briefed by hand, 499 T81) are said apart.

use l7r_base::builder_pool;

use crate::builder_tree::run;
use crate::told::layout_world;
use crate::world::{append, common_of, env, owe, pool_of, runner_knob, words};

// RED FIRST (497 T40; r655 in b9, 2026-12-20 02:41Z): a repair's builder the run list's sweep started has a `run-dispatch` move and no
// moved `owed` line, so its tree took an ordinary builder's place: the handout refused the next task, `7 builders' trees are held`.
#[test]
fn a_repair_the_run_list_started_holds_no_place_of_the_count() {
    let (dir, root) = layout_world("pool-count-run-list");
    let mut e = env(&dir);
    (e.cap, e.builders) = (2, 2);
    let take = |t: &str| run(&words(&["take", t, "9001-x"]), &root, &e);
    assert_eq!(take("T01").code, 0);
    runner_knob(&root);
    owe(&root, "r1", "T05");
    let repair = take("T05");
    assert_eq!(repair.code, 0, "{}", repair.stderr);
    let common = common_of(&root);
    append(
        &common.join("l7r-lane/lane.jsonl"),
        &format!("{{\"utc\":\"2026-11-26T12:01:00Z\",\"event\":\"move\",\"move\":\"run-dispatch\",\"task\":\"9001 T05 (repair r1)\",\"agent_log\":\"/a/r1.log\",\"builder\":\"{}\"}}", repair.stdout.trim()),
    );
    // make builder-next's line
    let (flying, said) = crate::builder_queue::in_flight(&common, &pool_of(&root), 2);
    assert_eq!(flying, 1, "{said}");
    let name = repair.stdout.trim().rsplit('/').next().unwrap().to_owned();
    let holds = said.contains(&format!("1 of 2 builders in flight (L7R_BUILDERS) (+1 repairs and fix-ups, outside the count: {name} repair r1)"));
    assert!(holds, "{said}");
    // the handout: one ordinary builder more, then the count is full
    let more = take("T02");
    assert_eq!(more.code, 0, "{}", more.stderr);
    let full = take("T03");
    assert_eq!(full.code, 2, "{}", full.stderr);
    assert!(
        full.stderr.contains("2 builders' trees are held") && !full.stderr.contains("T05"),
        "{}",
        full.stderr
    );
}

// The light builders are said apart from the Rust ones.
#[test]
fn the_count_s_line_says_the_light_builders_apart() {
    let (dir, root) = layout_world("pool-light-count-said");
    let common = common_of(&root);
    let tree = |name: &str, task: &str| builder_pool::Tree {
        tree: dir.join("repo/.worktrees").join(name),
        feature: "9001".to_owned(),
        tasks: vec![task.to_owned()],
        since: "2026-11-26T12:00:00Z".to_owned(),
    };
    let trees = [tree("b1", "T01"), tree("light1", "T02")];
    let (flying, said) = crate::builder_queue::in_flight(&common, &trees, 6);
    assert_eq!(flying, 1);
    let holds =
        said.contains("1 of 6 builders in flight (L7R_BUILDERS) (+1 light, by their own count)");
    assert!(holds, "{said}");
}
