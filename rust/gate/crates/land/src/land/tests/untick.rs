// A LANDING TICKS NOTHING, AND A LANE BATCH ASKS NO TICK CHECK (486 T07, plan D3; FR-003). WHY: since 486 T05 a box ticks inside the
// hand-in that carries its work, so a landing's tick checks guard a tick no landing makes - and on 2026-12-13 they held 26 of 477's
// hand-ins in lane-448 and lane-449 on three open round-arbiter fixes ("tick: refused - the round arbiter's tooling fix is open").

use l7r_gate_core::ci::fixtures::{git, put};

use super::*;

// An open round-arbiter fix in 449-x's own log, committed: every task's tick refuses it.
fn open_fix(fx: &Fx) {
    put(
        &fx.root,
        "specs/449-x/arbiter.jsonl",
        "{\"trigger\": \"round:x\", \"fix\": \"open\", \"tooling_fix\": \"the fix\"}\n",
    );
    git(&fx.root, &["add", "-A"]);
    git(&fx.root, &["commit", "-qm", "an open fix"]);
}

// RED FIRST: under a lane batch an open fix holds no landing - T1 lands, unticked, said owed; the old first pass refused it
// (exit 2, `tick: refused - the round arbiter's tooling fix is open`).
// Asserts TASK_TICK_BRANCH.landing_ticks_nothing.
#[test]
fn a_lane_batch_lands_past_an_open_fix() {
    let mut fx = fx("untick-lane-fix");
    open_fix(&fx);
    fx.land.root = l7r_shared::env::Rooted::with(fx.root.clone(), &[("L7R_LANE_BATCH", "449-1")]);
    assert_eq!(land(&fx), Ok(0), "{:?}", fx.said());
    let (out, err) = fx.said();
    assert!(!err.contains("tooling fix is open"), "{err}");
    has(&out, OWED_T1);
    assert!(out.ends_with("land: T1 landed, nothing ticked\n"), "{out}");
    assert_eq!(
        std::fs::read_to_string(fx.root.join("specs/449-x/tasks.md")).unwrap(),
        TASKS
    );
}

// ...while a hand landing (no lane batch) still asks the tick's checks of a box left open, and the open fix refuses it.
// Asserts TASK_TICK_BRANCH.landing_ticks_nothing.
#[test]
fn a_hand_landing_still_asks_the_tick_s_checks() {
    let fx = fx("untick-hand-fix");
    open_fix(&fx);
    assert_eq!(land(&fx), Ok(2));
    has(
        &fx.said().1,
        "T1: tick: refused - the round arbiter's tooling fix is open",
    );
}

// The first pass alone, as the lane's gated attempt asks it: under a lane batch none of three tasks - two held by the open fix, one
// already ticked - is refused (the old pass: two rows).
// Asserts TASK_TICK_BRANCH.landing_ticks_nothing.
#[test]
fn a_lane_batch_s_first_pass_asks_no_tick_check() {
    let mut fx = fx("untick-first-pass");
    let d = fx.root.join("specs/449-x");
    put(
        &d,
        "tasks.md",
        "- [ ] T1 one\n- [ ] T2 two\n- [x] T3 three\n",
    );
    open_fix(&fx);
    fx.land.root = l7r_shared::env::Rooted::with(fx.root.clone(), &[("L7R_LANE_BATCH", "449-1")]);
    let stops = fx
        .land
        .cheap_refusals(
            &d,
            &tasks(&["T1", "T2", "T3"]),
            NOTE,
            &crate::land::Pass::Landing,
            None,
        )
        .unwrap();
    assert!(stops.is_empty(), "{stops:?}");
}
