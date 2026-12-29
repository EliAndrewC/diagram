// A hand `make tick` of a task whose hand-in is on `origin/main`, its box open, goes. `make builder-next` lists such a task as owed its
// tick, and the lane makes no tick itself, so a refusal here would hold the task for good.

use karo_gate_core::ci::fixtures::{git, put};

use super::super::cli_with;
use crate::tests::{env_of, held_repo, root_of, REASON};

fn words(a: &[&str]) -> Vec<String> {
    a.iter().map(|s| (*s).to_owned()).collect()
}

// No line of the lane's log need name the task.
// Asserts TASK_TICK_BRANCH.done_on_develop.
#[test]
fn a_hand_tick_of_a_task_owed_its_tick_goes_with_no_lane_line() {
    let dir = held_repo("owed-by-lane");
    let root = root_of(&dir);
    let head = git(&root, &["rev-parse", "HEAD"]);
    let head = head.trim();
    let done = format!("{{\"utc\": \"2026-12-12T21:00:00Z\", \"event\": \"done\", \"tree\": \"/t\", \"detail\": \"9001 T02\", \"commit\": \"{head}\", \"handed_in\": true, \"base\": \"staged\"}}\n");
    put(
        &root,
        &format!(".git/{}", karo_text::names::POOL_LOG),
        &done,
    );
    let env = env_of(&[
        ("PLAN_REVIEW_OK", REASON),
        ("KARO_GATE_TREE", &root.to_string_lossy()),
    ]);
    let owed = cli_with(&words(&["9001", "T02", "n"]), &root, &env);
    assert_eq!(owed.code, 0, "{}{}", owed.stdout, owed.stderr);
    let other = cli_with(&words(&["9001", "T01", "n"]), &root, &env);
    assert_eq!(other.code, 0, "{}", other.stderr);
}
