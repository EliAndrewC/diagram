// A TASK BRANCH AT ITS HOLD'S START IS NO DONE COMMIT (477 T491): r498's builder re-based its tree, handed out on
// `task/477-T464` at `develop`'s tip, onto `staging` by hand, leaving the branch at the handout's base unchecked out; the hand-in
// then read that `develop` commit as T464's done commit not yet carried and named `make carry` of it, which would have carried a
// `develop` filing. The branch at the base the registry records for the tasks' held tree holds nothing of theirs.

use super::{world, OLD, SHA};

const BRANCH: &str = "refs/heads/task/9001-T01";

#[test]
fn a_hand_in_reads_no_done_commit_from_its_task_branch_left_at_the_hold_s_base() {
    // the handout's base: a develop commit the clone's HEAD lacks, the task branch left there
    let w = world("done-at-base", "T01");
    w.waits(BRANCH, OLD, "develop: a filing taken");
    w.started(OLD);
    w.change("??", "scripts/n.py", "n = 1\n");
    // RED FIRST: refused - "refs/heads/task/9001-T01 (<base>, \"develop: a filing taken\") is done and not yet carried"
    let said = w.done("T01", "9001 T01: built at staging");
    assert_eq!(said.code, 0, "{}{}", said.stdout, said.stderr);
    let carried = said.stdout.contains(&format!("COMMIT={OLD}"));
    assert!(!carried, "{}", said.stdout);
}

#[test]
fn a_task_branch_past_the_hold_s_base_still_waits_on_its_carry() {
    let w = world("done-past-base", "T01");
    w.waits(BRANCH, OLD, "9001 T01: an earlier hand-in");
    w.started(SHA);
    w.change("??", "scripts/n.py", "n = 1\n");
    let said = w.done("T01", "9001 T01: built at staging");
    w.refused(&said, "is done and not yet carried");
}
