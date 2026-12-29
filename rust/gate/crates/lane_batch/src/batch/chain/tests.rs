// A hand-in carried with the changes it is built on: a repair built on its own ejected change, and a dependency ejected and
// unanswered, landed, off the lane, or already in the batch.

use std::collections::BTreeSet;

use karo_lane::lane_log::built::bases::Bases;
use serde_json::{json, Value};

use super::chained;
use crate::batch::{form, LANE_MAX};
use crate::log::{self, HandInState, World};

const B39: &str = "b39f875c3344a4e6cafff838e12de6705f30667a";
const R369: &str = "91b6941ba53184733781c575024aa9db417a75e0";
const FC8: &str = "fc8f56713b0392394442ad7d70081fa67e33f774";
const OTHER: &str = "dddddddddd4444444444444444444444444444444";
const LATER: &str = "eeeeeeeeee5555555555555555555555555555555";

fn done(detail: &str, commit: &str, built_on: &[&str]) -> Value {
    json!({"utc": "u", "event": "done", "tree": "/b", "detail": detail, "commit": commit, "handed_in": true, "base": "staged", "built_on": built_on})
}

// The lines of batch lane-321, which ejected `change` as `repair`.
fn ejected(change: &str, repair: &str) -> Vec<Value> {
    vec![
        json!({"event": "batch", "batch": "lane-321", "changes": [change]}),
        json!({"event": "eject", "batch": "lane-321", "change": change, "repair": repair, "why": "refusal"}),
        json!({"event": "landed", "batch": "lane-321", "landed": [], "ejected": [change]}),
    ]
}

// The batch `chained` makes of `pool`'s hand-ins over the lane's log `lane`, `on_main` read landed: its commits, and the wait's
// change, dependency and state.
fn run(
    pool: &[Value],
    lane: &[Value],
    on_main: &[&str],
) -> (Vec<String>, Option<(String, String, HandInState)>) {
    run_off(pool, lane, on_main, &[])
}

// [`run`] with the hand-ins `off` put off (`held::put_off`): in the pool, but not the batch's to form.
fn run_off(
    pool: &[Value],
    lane: &[Value],
    on_main: &[&str],
    off: &[&str],
) -> (Vec<String>, Option<(String, String, HandInState)>) {
    let all = log::hand_ins(pool);
    let hand_ins: Vec<_> = all
        .iter()
        .filter(|h| !off.contains(&h.commit.as_str()))
        .cloned()
        .collect();
    let on_main: BTreeSet<String> = on_main.iter().map(|s| (*s).to_owned()).collect();
    let batches = log::batches(lane);
    let w = World {
        hand_ins: &hand_ins,
        all: &all,
        on_main: &on_main,
        log: lane,
        batches: &batches,
    };
    let rows = pool.to_vec().into();
    let built_on = |c: &str| -> Vec<String> {
        karo_lane::lane_log::built::built_on(&rows, &rows, &Bases::default(), c)
            .into_iter()
            .map(str::to_owned)
            .collect()
    };
    let c = chained(
        &w,
        form(&w, LANE_MAX),
        &built_on,
        &karo_lane::lane_log::moots(pool),
    );
    (
        c.batch.iter().map(|h| h.commit.clone()).collect(),
        c.wait
            .map(|x| (x.change.commit.clone(), x.on.commit.clone(), x.state)),
    )
}

// [`B39`] was ejected and is superseded by its repair [`R369`], which is built on it (its `done` line's `built_on`). Batched alone,
// the repair would stop in conflict, so the batch carries the two in order.
#[test]
fn a_repair_built_on_its_ejected_change_is_batched_with_it_in_order() {
    let pool = [
        done("484 T13", B39, &[]),
        done("484 T13", R369, &[B39, FC8]),
    ];
    let (batch, wait) = run(&pool, &ejected(B39, "r369"), &[]);
    assert_eq!(batch, [B39, R369]);
    assert!(wait.is_none());
}

// A dependency ejected and unanswered. A hand-in of another task built on [`B39`], while its repair is still open, cannot be
// carried without it, nor with it, since its red stands. The batch is cut short of the hand-in, those before it are batched, and
// the wait names both.
// Asserts DEPENDENT_WAITS_FOR_REPAIR.nothing_passes_it.
#[test]
fn a_hand_in_built_on_an_ejected_change_its_repair_not_in_waits_and_cuts_the_batch() {
    let pool = [
        done("484 T13", B39, &[]),
        done("470 T9", OTHER, &[]),
        done("484 T23", R369, &[B39]),
        done("462 T1", LATER, &[]),
    ];
    let (batch, wait) = run(&pool, &ejected(B39, "r369"), &[]);
    assert_eq!(batch, [OTHER]);
    assert_eq!(
        wait,
        Some((
            R369.to_owned(),
            B39.to_owned(),
            HandInState::Ejected("r369".to_owned())
        ))
    );
}

// Nothing is added for a dependency already landed, one off the lane (no hand-in names it) or one the batch already carries ahead.
#[test]
fn a_landed_an_unknown_or_an_already_batched_dependency_adds_nothing() {
    let pool = [
        done("470 T9", OTHER, &[]),
        done("462 T1", FC8, &[]),
        done("484 T23", R369, &[FC8, OTHER, LATER]),
    ];
    let (batch, wait) = run(&pool, &[], &[FC8]);
    assert_eq!(batch, [OTHER, R369]);
    assert!(wait.is_none());
}

// A resume keeps the change a later one of the batch is built on, and that one alone.
#[test]
fn carried_ahead_names_the_changes_a_later_one_is_built_on() {
    let pool = [
        done("484 T13", B39, &[]),
        done("470 T9", OTHER, &[]),
        done("484 T13", R369, &[B39, FC8]),
    ];
    let all = log::hand_ins(&pool);
    let rows = pool.to_vec().into();
    let kept = super::carried_ahead(&all, &|c| {
        karo_lane::lane_log::built::built_on(&rows, &rows, &Bases::default(), c)
    });
    assert_eq!(kept, [B39]);
}

// A dependency whose repair `make repair-moot` answered: its change is on origin/main already, so it is read as landed though its
// state stays `Ejected`. Nothing is carried ahead, there is no wait, and the dependent is batched.
#[test]
fn a_hand_in_built_on_an_ejected_change_whose_repair_is_moot_is_batched() {
    let pool = [
        done("484 T13", B39, &[]),
        done("470 T9", OTHER, &[]),
        done("484 T23", R369, &[B39]),
        json!({"utc": "u", "event": "moot", "repair_of": "r369", "moot": "its code is on origin/main"}),
    ];
    let (batch, wait) = run(&pool, &ejected(B39, "r369"), &[]);
    assert_eq!(batch, [OTHER, R369]);
    assert!(wait.is_none());
}

// A superseded dependency whose superseder is not in the batch: the repair [`R369`] is put off (`held::put_off`), so a hand-in of
// another task built on [`B39`] waits. Carried, [`B39`]'s red would stand with nothing to answer it.
// Asserts DEPENDENT_WAITS_FOR_REPAIR.nothing_passes_it.
#[test]
fn a_hand_in_built_on_a_superseded_change_its_superseder_put_off_waits() {
    let pool = [
        done("484 T13", B39, &[]),
        done("470 T9", OTHER, &[]),
        done("484 T13", R369, &[B39]),
        done("484 T23", LATER, &[B39]),
    ];
    let (batch, wait) = run_off(&pool, &ejected(B39, "r369"), &[], &[R369]);
    assert_eq!(batch, [OTHER]);
    assert_eq!(
        wait,
        Some((LATER.to_owned(), B39.to_owned(), HandInState::Superseded))
    );
}

// A dependency waiting ahead of its successor in hand-in order is batched once, where it stands: the successor adds nothing.
#[test]
fn a_dependency_waiting_ahead_in_the_batch_is_carried_once() {
    let pool = [done("484 T13", B39, &[]), done("484 T23", R369, &[B39])];
    let (batch, wait) = run(&pool, &[], &[]);
    assert_eq!(batch, [B39, R369]);
    assert!(wait.is_none());
}

// A dependency handed in after its successor, still waiting, cuts the batch at the successor: the wait names its state.
// Asserts DEPENDENT_WAITS_FOR_REPAIR.nothing_passes_it.
#[test]
fn a_dependency_handed_in_later_cuts_the_batch_waiting() {
    let pool = [done("484 T23", R369, &[B39]), done("484 T13", B39, &[])];
    let (batch, wait) = run(&pool, &[], &[]);
    assert!(batch.is_empty());
    assert_eq!(
        wait,
        Some((R369.to_owned(), B39.to_owned(), HandInState::Waiting))
    );
}

// A superseder formed behind a hand-in that waits. The repair [`R369`] is formed after a hand-in of another task built on [`B39`],
// and is itself built on [`FC8`], ejected with no repair handed in. The repair waits, so [`B39`] carried ahead of the first would
// land with nothing to answer its red: the batch is cut back to before that hand-in, and the wait names the repair's.
// Asserts DEPENDENT_WAITS_FOR_REPAIR.nothing_passes_it.
#[test]
fn a_hand_in_whose_superseded_dependency_is_answered_only_past_a_wait_is_cut() {
    let pool = [
        done("484 T13", B39, &[]),
        done("484 T23", FC8, &[]),
        done("470 T9", OTHER, &[B39]),
        done("484 T13", R369, &[B39, FC8]),
    ];
    let lane = [
        json!({"event": "batch", "batch": "lane-321", "changes": [B39, FC8]}),
        json!({"event": "eject", "batch": "lane-321", "change": B39, "repair": "r369", "why": "refusal"}),
        json!({"event": "eject", "batch": "lane-321", "change": FC8, "repair": "r400", "why": "refusal"}),
        json!({"event": "landed", "batch": "lane-321", "landed": [], "ejected": [B39, FC8]}),
    ];
    let (batch, wait) = run(&pool, &lane, &[]);
    assert!(batch.is_empty(), "{batch:?}");
    assert_eq!(
        wait,
        Some((
            R369.to_owned(),
            FC8.to_owned(),
            HandInState::Ejected("r400".to_owned())
        ))
    );
}
