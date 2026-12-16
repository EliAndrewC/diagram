// 486 T06 (plan D3): a hand `make tick` of a task whose hand-in is on `origin/main`, its box open - what `make builder-next` lists
// owed its tick - goes. 477 T450 refused it until the lane's `owed-tick` line said the lane could not make it; the lane makes no
// tick since 486 T06 (its `owed_tick.rs` went), so that refusal would have held such a task for good (486 T13 ticks them by hand).

use l7r_gate_core::ci::fixtures::{git, put};

use super::super::cli_with;
use crate::tests::{env_of, repo, root_of, REASON};

fn words(a: &[&str]) -> Vec<String> {
    a.iter().map(|s| (*s).to_owned()).collect()
}

// RED FIRST (486 T06): a hand tick of a task whose hand-in main holds, no `owed-tick` line of the lane naming it, goes - before it
// was refused, "9001 T02 is owed its tick by the lane".
// Asserts TASK_TICK_BRANCH.done_on_develop.
#[test]
fn a_hand_tick_of_a_task_owed_its_tick_goes_with_no_lane_line() {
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
    let owed = cli_with(&words(&["9001", "T02", "n"]), &root, &env);
    assert_eq!(owed.code, 0, "{}{}", owed.stdout, owed.stderr);
    let other = cli_with(&words(&["9001", "T01", "n"]), &root, &env);
    assert_eq!(other.code, 0, "{}", other.stderr);
}
