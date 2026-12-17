// THE SLOT'S -j (477 T628, `slot/jobs.rs`): every cargo call that takes a build slot runs at that slot's fixed -j, so the slots
// bound the rustc at once machine-wide, not only the cargo calls.

use std::collections::BTreeMap;

use super::alone::fixture;
use super::slot::{quick, quiet};
use super::{world_with, World};
use crate::checks::scratch;
use crate::rustc::slot::jobs::{
    self, CARGO as JOBS, POOL, ROOM_DEFAULT, SMALL_DEFAULT, WIDE_DEFAULT,
};
use crate::rustc::slot::room::EXTRA_DEFAULT;
use crate::rustc::slot::{
    around, around_small, take, Slots, DEFAULT, SMALL, SMALL_DEFAULT as LANE,
};

fn wide_jobs() -> String {
    WIDE_DEFAULT.to_string()
}

fn args() -> Vec<String> {
    ["test", "--no-run"].map(str::to_owned).to_vec()
}

#[test]
fn a_wide_slot_and_the_lane_each_bound_the_cargo_they_start_at_their_own_jobs() {
    let (root, a) = fixture();
    let dir = scratch("jobs-bound");
    let world = world_with(&root, "exit 0").map(|w| World {
        slots: quick(&dir, 2),
        small: Slots {
            stem: "small",
            knob: SMALL,
            jobs: SMALL_DEFAULT,
            ..quick(&dir, 1)
        },
        ..w
    });
    // a wide build: the wide slot's -j
    let mut env = BTreeMap::new();
    let wide = around(&world, &args(), &mut env);
    assert!(wide.is_some());
    assert_eq!(
        env.get(JOBS).map(String::as_str),
        Some(wide_jobs().as_str())
    );
    drop(wide);
    // a build told alone in the lane: the lane's
    let mut env = BTreeMap::new();
    let lane = around_small(&world, &a, &args(), &mut env);
    assert!(lane.is_some());
    assert_eq!(
        env.get(JOBS).map(String::as_str),
        Some(SMALL_DEFAULT.to_string()).as_deref()
    );
    // the lane held, the build overflows into a wide slot: the wide slot's -j, for it holds a wide slot's place in the pool
    let mut env = BTreeMap::new();
    let over = around_small(&world, &a, &args(), &mut env);
    assert!(over.is_some());
    assert_eq!(
        env.get(JOBS).map(String::as_str),
        Some(wide_jobs().as_str())
    );
}

#[test]
fn a_call_past_the_ceiling_runs_without_a_slot_but_still_at_the_slots_jobs_and_no_slots_is_cargos_own(
) {
    let (root, _) = fixture();
    let dir = scratch("jobs-ceiling");
    let held = take(&quick(&dir, 1), "one\n", &mut quiet).hold;
    assert!(held.is_some());
    let waiter = world_with(&root, "exit 0").map(|w| World {
        slots: Slots {
            ceiling: std::time::Duration::ZERO,
            ..quick(&dir, 1)
        },
        ..w
    });
    let mut env = BTreeMap::new();
    assert!(around(&waiter, &args(), &mut env).is_none());
    assert_eq!(
        env.get(JOBS).map(String::as_str),
        Some(wide_jobs().as_str())
    );
    // no slots at all (`L7R_BUILD_SLOTS=0`, a run under a holder): nothing set, the holder's own -j inherited
    let off = world_with(&root, "exit 0");
    let mut env = BTreeMap::new();
    assert!(around(&off, &args(), &mut env).is_none());
    assert!(!env.contains_key(JOBS));
}

#[test]
fn the_default_pool_stays_under_the_samples_rustc() {
    // the counted wide slots at a wide slot's -j, the room slots at the room's, every lane place at the lane's: 477 T621's samples
    // bear 9
    let most = DEFAULT * WIDE_DEFAULT + EXTRA_DEFAULT * ROOM_DEFAULT + LANE * SMALL_DEFAULT;
    assert!(most <= POOL, "{most} rustc at once past {POOL}");
}

#[test]
fn the_knobs_set_each_sets_jobs_and_a_wide_lint_shares_its_slots() {
    let home = scratch("jobs-knobs");
    let env = |k: &str| match k {
        "L7R_BUILD_JOBS" => Some("4".to_owned()),
        "L7R_BUILD_JOBS_SMALL" => Some(" 0 ".to_owned()),
        _ => None,
    };
    let wide = Slots::of(&env, &home);
    let lane = Slots::small(&env, &home);
    assert_eq!((wide.jobs, lane.jobs), (4, 0));
    // no number reads as the default
    let junk = |k: &str| (k == jobs::WIDE).then(|| "lots".to_owned());
    assert_eq!(Slots::of(&junk, &home).jobs, WIDE_DEFAULT);
    // `0` is cargo's own: nothing set; no slots, nothing either (the holder's inherited)
    for slots in [&lane, &Slots::off()] {
        let mut env = BTreeMap::new();
        jobs::bound(&mut env, slots, None);
        assert!(env.is_empty());
        assert_eq!(jobs::of_hold(slots, None), 0);
    }
    // a wide lint's passes share their slot's -j, one at the least; `0` stays cargo's own
    for (width, each) in [(1, 4), (2, 2), (3, 1), (8, 1), (0, 4)] {
        assert_eq!(jobs::share(4, width), each, "{width}");
    }
    assert_eq!(jobs::share(0, 3), 0);
}
