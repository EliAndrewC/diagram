// A task branch at its hold's start is no done commit. A builder who moves their tree onto `staging` by hand leaves the branch at the
// handout's base, a commit of `develop`; read as the task's done commit not yet carried, it would refuse the hand-in and name `make
// carry` of a commit that is not the task's. The branch at the base the registry records for the tasks' held tree holds nothing of
// theirs.

use super::{world, OLD, SHA};

const BRANCH: &str = "refs/heads/task/9001-T01";

#[test]
fn a_hand_in_reads_no_done_commit_from_its_task_branch_left_at_the_hold_s_base() {
    // the handout's base: a develop commit the clone's HEAD lacks, the task branch left there
    let w = world("done-at-base", "T01");
    w.waits(BRANCH, OLD, "develop: a filing taken");
    w.started(OLD);
    w.change("??", "scripts/n.py", "n = 1\n");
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
