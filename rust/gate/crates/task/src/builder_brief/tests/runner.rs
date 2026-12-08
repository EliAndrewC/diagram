//! 468 T153 (r213, 2026-12-04): ONE REPAIR, ONE BUILDER. A hand brief of a repair the lane's runner owns is refused, naming
//! `REPAIR_HAND_OK`, and the runner's own brief (run under `L7R_LANE_AGENT`) of a repair whose tree a hand brief holds is refused,
//! its builder the session's; the runner's brief of a tree it briefed itself (a restart) is not.

use l7r_gate_core::ci::fixtures::put;

use super::{common_of, env, pool_of, run, words, world};

/// r213 as a taskless entry the runner's moved `owed` line owns (468 T141's rule; a taking's own entry, `why` `main`, is the
/// runner's by the same reading and its handout needs the gate binary's land doors), the knob `runner`.
fn owned(root: &std::path::Path) {
    let change = "8".repeat(40);
    put(
        &common_of(root),
        "l7r-lane/repairs.jsonl",
        &format!("{{\"utc\": \"2026-12-04T13:06:29Z\", \"repair\": \"r213\", \"feature\": \"\", \"tasks\": [], \"kind\": \"fix\", \"ejected\": [\"{change}\"], \"batch\": \"check-9\", \"why\": \"red\", \"units\": [\"hooks-changed\"], \"attempt\": \"/l/a.log\"}}\n"),
    );
    put(
        &common_of(root),
        "l7r-lane/lane.jsonl",
        &format!("{{\"utc\": \"2026-12-04T13:06:29Z\", \"event\": \"eject\", \"batch\": \"check-9\", \"change\": \"{change}\", \"repair\": \"r213\", \"why\": \"red\"}}\n{{\"utc\": \"2026-12-04T13:12:05Z\", \"event\": \"owed\", \"id\": \"check-9\", \"repair\": \"r213\", \"line\": \"lane: r213\", \"moved\": true}}\n"),
    );
    put(
        root,
        l7r_shared::switches::FILE,
        "{\"lane-dispatch\": {\"state\": \"runner\"}}",
    );
}

const ASK: [&str; 10] = ["r213", "main", "fix", "", "", "", "", "", "", "r213"];

#[test]
fn a_hand_brief_of_a_repair_the_runner_owns_is_refused_and_the_runner_s_brief_of_a_hand_held_tree_too(
) {
    let (dir, root) = world("brief-runner-owned");
    owned(&root);
    let mut e = env(&dir);
    let hand = run(&words(&ASK), &root, &e, "");
    assert_eq!(hand.code, 2, "{}", hand.stdout);
    assert_eq!(hand.stderr, "builder-brief: refused - REPAIR=r213 is the lane's runner's: the lane's runner owns it (lane-dispatch=runner): its builder started or due, or its lint head start running - it wakes the session if that builder hands in nothing. A hand brief would start a second builder for it (r213, 2026-12-04). Only where the runner cannot start it: REPAIR_HAND_OK=\"<why, two words or more>\"\n");
    assert!(pool_of(&root).is_empty());
    // the escape: briefed by hand, said, its line of the pool's log no runner's
    e.repair_hand = "the runner is stopped".to_owned();
    let passed = run(&words(&ASK), &root, &e, "");
    assert_eq!(passed.code, 0, "{}", passed.stderr);
    assert!(passed.stderr.contains("builder-brief: REPAIR=r213 is the lane's runner's; briefed by hand on REPAIR_HAND_OK: the runner is stopped\n"), "{}", passed.stderr);
    assert_eq!(pool_of(&root)[0].holder(), "main r213");
    let log = std::fs::read_to_string(common_of(&root).join("builder-pool.log")).unwrap();
    assert!(!log.contains("\"runner\""), "{log}");
    // the runner's own brief now: refused, the tree the hand brief's
    e.repair_hand = String::new();
    e.lane_agent = true;
    let runner = run(&words(&ASK), &root, &e, "");
    assert_eq!(runner.code, 2, "{}", runner.stdout);
    let tree = pool_of(&root)[0].tree.clone();
    assert_eq!(runner.stderr, format!("builder-brief: refused - REPAIR=r213 is held by a hand brief in {} (main r213): its builder is the session's, so the runner starts none (r213, 2026-12-04)\n", tree.display()));
    drop(dir);
}

#[test]
fn the_runner_s_own_brief_passes_and_again_on_its_own_tree() {
    let (dir, root) = world("brief-runner-own");
    owned(&root);
    let mut e = env(&dir);
    e.lane_agent = true;
    let first = run(&words(&ASK), &root, &e, "");
    assert_eq!(first.code, 0, "{}", first.stderr);
    let log = std::fs::read_to_string(common_of(&root).join("builder-pool.log")).unwrap();
    assert!(log.contains("\"repair\":\"r213\""), "{log}");
    assert!(log.contains("\"runner\":true"), "{log}");
    // a restart: the runner's brief of the tree its own brief holds
    let again = run(&words(&ASK), &root, &e, "");
    assert_eq!(again.code, 0, "{}", again.stderr);
    assert_eq!(pool_of(&root).iter().filter(|t| !t.free()).count(), 1);
    drop(dir);
}

/// 477 T207 (r385, 2026-12-08): the runner briefed r385 into b5 at 17:40:47Z and wrote its moved `owed` line only at 17:42:09Z;
/// the hand brief at 17:41:19Z between them found no line owning it and started a second builder in the same tree. Here the lane's
/// log holds the eject alone: the runner's brief holds the tree, and a hand brief is refused on it, `REPAIR_HAND_OK` its escape.
#[test]
fn a_hand_brief_of_a_repair_whose_tree_holds_the_runner_s_brief_is_refused_before_its_owed_line() {
    let (dir, root) = world("brief-runner-unowed");
    owned(&root);
    let change = "8".repeat(40);
    put(
        &common_of(&root),
        "l7r-lane/lane.jsonl",
        &format!("{{\"utc\": \"2026-12-04T13:06:29Z\", \"event\": \"eject\", \"batch\": \"check-9\", \"change\": \"{change}\", \"repair\": \"r213\", \"why\": \"red\"}}\n"),
    );
    let mut e = env(&dir);
    e.lane_agent = true;
    let started = run(&words(&ASK), &root, &e, "");
    assert_eq!(started.code, 0, "{}", started.stderr);
    let tree = pool_of(&root)[0].tree.clone();
    e.lane_agent = false;
    let hand = run(&words(&ASK), &root, &e, "");
    assert_eq!(hand.code, 2, "{}", hand.stdout);
    assert_eq!(hand.stderr, format!("builder-brief: refused - REPAIR=r213 is held by the lane's runner's brief in {} (main r213): its builder is started, so a hand brief would start a second one in its tree (r385, 2026-12-08). Only where that builder is gone: REPAIR_HAND_OK=\"<why, two words or more>\"\n", tree.display()));
    // the escape: briefed by hand, said
    e.repair_hand = "its builder is gone".to_owned();
    let passed = run(&words(&ASK), &root, &e, "");
    assert_eq!(passed.code, 0, "{}", passed.stderr);
    assert!(passed.stderr.contains("builder-brief: REPAIR=r213 is held by the lane's runner's brief; briefed by hand on REPAIR_HAND_OK: its builder is gone\n"), "{}", passed.stderr);
    drop(dir);
}
