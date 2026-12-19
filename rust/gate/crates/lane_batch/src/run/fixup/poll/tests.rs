// The step's ask of a batch awaiting its fix-up, its order walked on scripted outcomes (491 T06, plan D1, D4): no git, no `make`.

use super::*;

// The calls asked of a batch awaiting its fix-up, each answered `true` where `yes` names it, and the step's end.
fn walk(yes: &[Do]) -> (Vec<Do>, bool) {
    let mut asked = Vec::new();
    let end = drive(&true, next, |a| {
        asked.push(a);
        Ok((a, yes.contains(&a)))
    });
    (asked, end.unwrap())
}

const FIRST: [Do; 5] = [Do::Adopt, Do::Settle, Do::Reply, Do::Held, Do::Brief];

// The calls of [`FIRST`], then `rest`.
fn then(rest: &[Do]) -> Vec<Do> {
    [&FIRST[..], rest].concat()
}

#[test]
fn a_batch_that_awaits_no_fix_up_is_passed_by() {
    assert_eq!(next(&false, &[]), Action::End(false));
}

#[test]
fn an_attempt_a_killed_runner_left_adopted_is_the_step_s_turn() {
    assert_eq!(walk(&[Do::Adopt]), (vec![Do::Adopt], true));
}

#[test]
fn a_batch_settled_that_cannot_be_read_again_is_left_for_the_next_poll() {
    assert_eq!(walk(&[]), (vec![Do::Adopt, Do::Settle], false));
}

#[test]
fn a_batch_still_waiting_is_never_run_and_said_again_past_the_ceiling() {
    let waits = [Do::Settle, Do::Waits];
    let rest = [Do::Waits, Do::Supersede, Do::Reowe];
    assert_eq!(walk(&waits), (then(&rest), false));
}

#[test]
fn a_waiting_batch_main_holds_whole_ends_superseded_and_is_the_step_s_turn() {
    let held = [Do::Settle, Do::Waits, Do::Supersede];
    assert_eq!(walk(&held), (then(&held[1..]), true));
}

#[test]
fn an_arrived_commit_runs_the_batch_once_its_review_s_reply_is_in() {
    let ran = walk(&[Do::Settle]);
    assert_eq!(ran, (then(&[Do::Waits, Do::Reviewing, Do::Run]), true));
    let owed = walk(&[Do::Settle, Do::Reviewing]);
    assert_eq!(owed, (then(&[Do::Waits, Do::Reviewing]), false));
}

#[test]
fn a_head_start_still_held_briefs_no_builder() {
    let (asked, _) = walk(&[Do::Settle, Do::Held]);
    assert!(!asked.contains(&Do::Brief));
    assert_eq!(asked[3..5], [Do::Held, Do::Waits]);
}
