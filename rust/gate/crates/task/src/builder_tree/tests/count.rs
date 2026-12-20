// THE STEPPED COUNT BOUNDS THE TREES HELD (470 T66): at the builder count the handout reads, a new tree is refused - a free warm
// one too - while a tree the tasks hold is handed back and a repair the lane owes takes one past the count; each refusal a line of
// the pool's log.

use super::{common_of, env, layout_world, pool_of, words};
use crate::builder_tree::run;

// The lane's repair `id` of 9001 `task`, ejected from lane-1 and owed, written into `root`'s lane files.
fn owe(root: &std::path::Path, id: &str, task: &str) {
    let lane = common_of(root).join("l7r-lane");
    std::fs::create_dir_all(&lane).unwrap();
    let append = |file: &str, line: String| {
        let path = lane.join(file);
        let was = std::fs::read_to_string(&path).unwrap_or_default();
        std::fs::write(&path, format!("{was}{line}\n")).unwrap();
    };
    append("repairs.jsonl", format!("{{\"utc\": \"2026-12-02T05:28:21Z\", \"repair\": \"{id}\", \"feature\": \"9001-x\", \"tasks\": [\"{task}\"], \"kind\": \"fix\", \"ejected\": [\"0123456789abcdef0123456789abcdef0123456{}\"], \"batch\": \"lane-1\", \"why\": \"red\", \"units\": [\"rust/gate lint\"], \"attempt\": \"/c/.git/l7r-lane/attempts/lane-1-1.log\"}}", &id[1..]));
    append("lane.jsonl", format!("{{\"utc\": \"2026-12-02T05:28:21Z\", \"event\": \"eject\", \"batch\": \"lane-1\", \"change\": \"0123456789abcdef0123456789abcdef0123456{}\", \"repair\": \"{id}\", \"why\": \"red\"}}", &id[1..]));
}

#[test]
fn a_new_tree_waits_at_the_stepped_count_a_free_warm_one_too_and_an_owed_repair_passes() {
    // RED FIRST (470 T66; 2026-12-01..02): at a stepped count of 2 the pool held 3.90 trees time-weighted - 325 of 478 takes found
    // the trees held at or past the count the handout read, since only a NEW tree past the unlowered cap was ever refused
    let (dir, root) = layout_world("pool-count");
    let mut e = env(&dir);
    e.cap = 4;
    for t in ["T01", "T02", "T03"] {
        let r = run(&words(&["take", t, "9001-x"]), &root, &e);
        assert_eq!(r.code, 0, "{}", r.stderr);
    }
    // the sampler steps the count to 2; T03's builder hands in, leaving a free warm tree
    e.builders = 2;
    let released = run(&words(&["release", "T03", "9001-x"]), &root, &e);
    assert_eq!(released.code, 0, "{}", released.stderr);
    let refused = run(&words(&["take", "T04", "9001-x"]), &root, &e);
    assert_eq!(refused.code, 2, "{}", refused.stderr);
    assert!(
        refused.stderr.starts_with("builder-tree: refused - no tree handed out: 2 builders' trees are held, at or past the builder count of 2")
            && refused.stderr.contains("held by 9001 T01 since")
            && refused.stderr.ends_with("make sampler shows the readings that step the count back up\n"),
        "{}",
        refused.stderr
    );
    // a tree the tasks already hold is handed back at the count
    let again = run(&words(&["take", "T01", "9001-x"]), &root, &e);
    assert_eq!(again.code, 0, "{}", again.stderr);
    // the lane's repair of T05 owed: it takes the free tree past the count (470 T28)
    owe(&root, "r1", "T05");
    let repair = run(&words(&["take", "T05", "9001-x"]), &root, &e);
    assert_eq!(repair.code, 0, "{}", repair.stderr);
    // one builder hands in: 2 held (T02 and the repair) - still at the count
    assert_eq!(
        run(&words(&["release", "T01", "9001-x"]), &root, &e).code,
        0
    );
    assert_eq!(run(&words(&["take", "T04", "9001-x"]), &root, &e).code, 2);
    // the count steps back up: handed out
    e.builders = 3;
    let up = run(&words(&["take", "T04", "9001-x"]), &root, &e);
    assert_eq!(up.code, 0, "{}", up.stderr);
    // each refusal a line of the pool's log
    let log = std::fs::read_to_string(common_of(&root).join("builder-pool.log")).unwrap();
    let refusals: Vec<String> = log
        .lines()
        .map(|l| serde_json::from_str::<serde_json::Value>(l).unwrap())
        .filter(|l| l["event"] == "count-refused")
        .map(|l| {
            format!(
                "{} {} {}",
                l["detail"].as_str().unwrap(),
                l["held"],
                l["builders"]
            )
        })
        .collect();
    assert_eq!(refusals, ["9001 T04 2 2", "9001 T04 2 2"]);
}

#[test]
fn a_ticked_task_s_tree_is_named_held_before_the_count_refuses() {
    // 468 T172: the fixture's T09 is ticked, its tree left held (its builder may still be working) and named with its release
    // ahead of the count's refusal, which counts it with T01 and T02
    let (dir, root) = layout_world("pool-count-landed");
    let mut e = env(&dir);
    e.cap = 4;
    for t in ["T01", "T02", "T09"] {
        let r = run(&words(&["take", t, "9001-x"]), &root, &e);
        assert_eq!(r.code, 0, "{}", r.stderr);
    }
    e.builders = 3;
    let refused = run(&words(&["take", "T04", "9001-x"]), &root, &e);
    assert_eq!(refused.code, 2, "{}", refused.stderr);
    assert!(refused.stderr.starts_with("builder-tree: ") && refused.stderr.contains("is held by 9001 T09, whose tasks are all ticked: left held - its builder's make builder-done frees it, or make builder-tree-release T=T09 F=9001 once that builder has ended\nbuilder-tree: refused - no tree handed out: 3 builders' trees are held"), "{}", refused.stderr);
    assert_eq!(pool_of(&root).iter().filter(|t| !t.free()).count(), 3);
}

#[test]
fn a_fix_up_the_runner_holds_for_its_gate_s_end_takes_a_tree_past_the_count() {
    // RED FIRST (468 T155; lane-168's r218, 2026-12-05): a fix-up filed early is written `owed` moved and deferred - the runner's
    // to brief at its gate's end - so the queue passed it over as the runner's (468 T141) and the count did not read it as owed:
    // the runner's brief at 01:54:11Z was count-refused (2 held, 2 builders) and the fix-up fell to the session
    let (dir, root) = layout_world("pool-count-deferred");
    let mut e = env(&dir);
    e.cap = 4;
    for t in ["T01", "T02"] {
        let r = run(&words(&["take", t, "9001-x"]), &root, &e);
        assert_eq!(r.code, 0, "{}", r.stderr);
    }
    e.builders = 2;
    l7r_lane::tiers::set(
        &root,
        l7r_lane::tiers::LANE_DISPATCH,
        "runner",
        l7r_lane::tiers::By {
            why: "468 T155's test",
            who: "test",
            utc: "2026-12-05T01:40:00Z",
        },
    )
    .unwrap();
    owe(&root, "r1", "T05");
    let lane = common_of(&root).join("l7r-lane/lane.jsonl");
    let was = std::fs::read_to_string(&lane).unwrap();
    std::fs::write(&lane, format!("{was}{{\"utc\": \"2026-12-05T01:48:16Z\", \"event\": \"owed\", \"batch\": \"lane-1\", \"repair\": \"r1\", \"line\": \"lane: ...\", \"moved\": true, \"deferred\": true}}\n")).unwrap();
    assert!(
        l7r_queue::builder_queue::repairs::runner_owned(&common_of(&root))
            .contains(&"r1".to_owned())
    );
    let repair = run(&words(&["take", "T05", "9001-x"]), &root, &e);
    assert_eq!(repair.code, 0, "{}", repair.stderr);
    // an ordinary task still waits at the count
    assert_eq!(run(&words(&["take", "T04", "9001-x"]), &root, &e).code, 2);
}

// The knob `lane-dispatch` at `runner` in `root`.
fn runner_knob(root: &std::path::Path) {
    l7r_lane::tiers::set(
        root,
        l7r_lane::tiers::LANE_DISPATCH,
        "runner",
        l7r_lane::tiers::By {
            why: "468 T219's test",
            who: "test",
            utc: "2026-12-05T12:00:00Z",
        },
    )
    .unwrap();
}

// The runner's `owed` line for repair `id`, moved, its builder started in `tree`.
fn started(root: &std::path::Path, id: &str, tree: &str) {
    let lane = common_of(root).join("l7r-lane/lane.jsonl");
    let was = std::fs::read_to_string(&lane).unwrap();
    std::fs::write(&lane, format!("{was}{{\"utc\": \"2026-12-05T12:00:01Z\", \"event\": \"owed\", \"batch\": \"lane-1\", \"repair\": \"{id}\", \"line\": \"lane: ...\", \"moved\": true, \"builder\": \"{tree}\"}}\n")).unwrap();
}

#[test]
fn the_runner_s_fix_up_builder_starts_on_a_full_pool_and_holds_no_place_of_the_count() {
    // RED FIRST (468 T219; the GM 2026-12-05): a fix-up or repair builder the lane's runner starts is outside the builder count -
    // on a full pool its brief was refused at the cap, and once started its tree took an ordinary builder's place
    let (dir, root) = layout_world("pool-count-runner");
    let mut e = env(&dir);
    e.cap = 2;
    e.builders = 2;
    for t in ["T01", "T02"] {
        let r = run(&words(&["take", t, "9001-x"]), &root, &e);
        assert_eq!(r.code, 0, "{}", r.stderr);
    }
    runner_knob(&root);
    owe(&root, "r1", "T05");
    // the runner's own brief of r1 (its marker set): a new tree past the full pool
    e.lane_agent = true;
    let fixup = run(&words(&["take", "T05", "9001-x"]), &root, &e);
    assert_eq!(fixup.code, 0, "{}", fixup.stderr);
    started(&root, "r1", fixup.stdout.trim());
    assert_eq!(pool_of(&root).iter().filter(|t| !t.free()).count(), 3);
    // and one no entry owes (set aside, held) is never refused for the count either
    let past = run(&words(&["take", "T06", "9001-x"]), &root, &e);
    assert_eq!(past.code, 0, "{}", past.stderr);
    assert_eq!(
        run(&words(&["release", "T06", "9001-x"]), &root, &e).code,
        0
    );
    // an ordinary builder hands in: one ordinary tree held of the count of 2, the fix-up's not counted - handed out
    e.lane_agent = false;
    assert_eq!(
        run(&words(&["release", "T02", "9001-x"]), &root, &e).code,
        0
    );
    let ordinary = run(&words(&["take", "T03", "9001-x"]), &root, &e);
    assert_eq!(ordinary.code, 0, "{}", ordinary.stderr);
    // T01 and T03 hold the count: the next ordinary one waits
    let waits = run(&words(&["take", "T04", "9001-x"]), &root, &e);
    assert_eq!(waits.code, 2, "{}", waits.stderr);
    assert!(
        waits
            .stderr
            .contains("2 builders' trees are held, at or past the builder count of 2")
            && !waits.stderr.contains("held by 9001 T05"),
        "{}",
        waits.stderr
    );
    // the count up to 3 and the cap with it: the fix-up's tree counts toward neither, so a new tree is made
    e.builders = 3;
    e.cap = 3;
    let up = run(&words(&["take", "T04", "9001-x"]), &root, &e);
    assert_eq!(up.code, 0, "{}", up.stderr);
    // every tree held, 3 ordinary at a count and cap of 4: the fix-up's tree not counted toward the cap, one more is made
    e.builders = 4;
    e.cap = 4;
    assert!(pool_of(&root).iter().all(|t| !t.free()));
    let more = run(&words(&["take", "T07", "9001-x"]), &root, &e);
    assert_eq!(more.code, 0, "{}", more.stderr);
    assert_eq!(pool_of(&root).len(), 5);
}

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
    assert!(
        said.contains("1 of 2 builders in flight (L7R_BUILDERS) (+1 the lane's runners started, outside the count)"),
        "{said}"
    );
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

// One JSON line appended to `path`, its directory made.
fn append(path: &std::path::Path, line: &str) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    let was = std::fs::read_to_string(path).unwrap_or_default();
    std::fs::write(path, format!("{was}{line}\n")).unwrap();
}

#[test]
fn a_tree_held_idle_with_its_runner_builder_ended_counts_nothing_until_briefed_again() {
    // RED FIRST (477 T698; 2026-12-17 ~05:0xZ): b5 held 477 T633's work with its run-list builder ended, waiting on T695, and
    // counted 5 of 5 while 4 built - T695, first on the run list, was refused "5 builders' trees are held"
    let (dir, root) = layout_world("pool-count-idle");
    let mut e = env(&dir);
    (e.cap, e.builders) = (2, 2);
    for t in ["T01", "T02"] {
        let r = run(&words(&["take", t, "9001-x"]), &root, &e);
        assert_eq!(r.code, 0, "{}", r.stderr);
    }
    let pool = pool_of(&root);
    let b = pool
        .iter()
        .find(|t| t.tasks == ["T01"])
        .unwrap()
        .tree
        .display()
        .to_string();
    let common = common_of(&root);
    let lane = common.join("l7r-lane/lane.jsonl");
    append(&lane, &format!("{{\"utc\":\"2026-11-26T12:01:00Z\",\"event\":\"move\",\"move\":\"run-dispatch\",\"task\":\"9001 T01\",\"agent_log\":\"/a/run-T01.log\",\"builder\":\"{b}\"}}"));
    append(&lane, "{\"utc\":\"2026-11-26T12:30:00Z\",\"event\":\"move\",\"move\":\"run-ended\",\"task\":\"9001 T01\",\"agent_log\":\"/a/run-T01.log\",\"owes\":true}");
    // T01's tree held idle: T03 takes a tree past it, the cap's place too (a new tree made)
    let past = run(&words(&["take", "T03", "9001-x"]), &root, &e);
    assert_eq!(past.code, 0, "{}", past.stderr);
    assert_eq!(pool_of(&root).iter().filter(|t| !t.free()).count(), 3);
    // T01 briefed again: its tree counts once more, and T04 is refused at 3 held
    append(&common.join("builder-pool.log"), &format!("{{\"utc\":\"2026-11-26T12:40:00Z\",\"event\":\"brief\",\"tree\":\"{b}\",\"detail\":\"9001 T01\",\"kind\":\"fix\"}}"));
    let refused = run(&words(&["take", "T04", "9001-x"]), &root, &e);
    assert_eq!(refused.code, 2, "{}", refused.stderr);
    assert!(
        refused.stderr.contains("3 builders' trees are held"),
        "{}",
        refused.stderr
    );
}

// 497 T07: a light task's repair takes a light tree, past the light count where the lane owes it, as a Rust one passes its own.
// States `BUILDER_TREES_FROM_POOL.made_by_pool`.
#[test]
fn a_light_task_s_owed_repair_takes_a_light_tree_past_the_light_count() {
    let (dir, root) = layout_world("pool-count-light");
    let mut e = env(&dir);
    (e.builders, e.lights) = (1, 1);
    l7r_gate_core::ci::fixtures::put(
        &crate::builder_tree::pool(&root).unwrap().clone,
        "specs/9001-x/tasks.md",
        "# Tasks\n\n- [ ] T01 [kind: docs/tooling] a guide\n- [ ] T02 [kind: docs/tooling] another\n",
    );
    let take = |t: &str| run(&words(&["take", t, "9001"]), &root, &e);
    assert_eq!(take("T01").code, 0);
    assert_eq!(take("T02").code, 2);
    owe(&root, "r1", "T02");
    let repair = take("T02");
    assert_eq!(repair.code, 0, "{}", repair.stderr);
    assert!(repair.stdout.ends_with("/light2\n"), "{}", repair.stdout);
}
