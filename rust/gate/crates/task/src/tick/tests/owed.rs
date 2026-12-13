//! 477 T450: a hand `make tick` of a task the lane owes its tick - its last hand-in on `origin/main`, its box open - is refused, so
//! the lane's step makes the one tick; once the lane has said it could not (its `owed-tick` line), the hand tick goes.

use l7r_gate_core::ci::fixtures::{git, put};

use super::super::cli_with;
use crate::tests::{env_of, repo, root_of, REASON};

fn words(a: &[&str]) -> Vec<String> {
    a.iter().map(|s| (*s).to_owned()).collect()
}

/// RED FIRST (477 T402's double tick, 2026-12-12): its hand-in 3462fa3343 on origin/main, the session ticked it on staging at
/// 16:28 and the lane ticked it on main at 16:43. A hand tick of such a task is refused, naming the lane's step; the lane's own
/// `owed` line saying it could not make the tick lets the hand tick through.
#[test]
fn a_hand_tick_of_a_task_the_lane_owes_its_tick_is_refused_until_the_lane_says_it_cannot() {
    let dir = repo("owed-by-lane");
    let root = root_of(&dir);
    let head = git(&root, &["rev-parse", "HEAD"]);
    let head = head.trim();
    let done = format!("{{\"utc\": \"2026-12-12T21:00:00Z\", \"event\": \"done\", \"tree\": \"/t\", \"detail\": \"9001 T02\", \"commit\": \"{head}\", \"handed_in\": true, \"base\": \"staged\"}}\n");
    put(
        &root,
        &format!(".git/{}", l7r_shared::builder_queue::LOG),
        &done,
    );
    let env = env_of(&[
        ("PLAN_REVIEW_OK", REASON),
        ("L7R_GATE_TREE", &root.to_string_lossy()),
    ]);
    let refused = cli_with(&words(&["9001", "T02", "n"]), &root, &env);
    assert_eq!(refused.code, 2, "{}{}", refused.stdout, refused.stderr);
    assert!(
        refused
            .stderr
            .contains("9001 T02 is owed its tick by the lane"),
        "{}",
        refused.stderr
    );
    // a task whose hand-in main does not hold is ticked by hand as before
    let other = cli_with(&words(&["9001", "T01", "n"]), &root, &env);
    assert_eq!(other.code, 0, "{}", other.stderr);
    // the lane said it could not make T02's tick: the hand tick its owed line names goes
    let lane = format!("{{\"event\": \"owed\", \"why\": \"owed-tick\", \"task\": \"9001 T02\", \"commit\": \"{head}\", \"refusal\": \"x\"}}\n");
    put(&root, ".git/l7r-lane/lane.jsonl", &lane);
    let after = cli_with(&words(&["9001", "T02", "n"]), &root, &env);
    assert_eq!(after.code, 0, "{}", after.stderr);
}
