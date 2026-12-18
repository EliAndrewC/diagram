// 464 T59: the runner's idle clock held while the open batch awaits the session - its tier review, or its fix-up (and so the
// fix-up's check) - so a reply recorded an hour after the batch was held is still taken at the next poll. Measured: lane-23 held
// for its fix-up's check from 18:22:28Z, its runner stopped `idle` at 19:22:32Z (`LANE_IDLE_S`), the check recorded after it taken
// by nobody until `make lane-start` at 19:27:43Z (lane.jsonl, 2026-11-29).

use std::cell::Cell;
use std::path::Path;

use serde_json::{json, Value};

use super::{work, Run};
use crate::log::{self, BatchState};

// The loop over the open batch `lane-5` held by `held` (its lines after the `batch` line), a step that closes the batch at its
// sixth tick (t = 1050) and a 30 s idle on a 10 s poll: the clock when the runner stopped, and the steps it ran.
fn held_until_landed(common: &Path, held: &[(&str, Value)], state: &BatchState) -> (f64, u32) {
    log::append(
        common,
        "t",
        "batch",
        &json!({"batch": "lane-5", "changes": ["aaaaaaa1"]}),
    )
    .unwrap();
    for (event, fields) in held {
        log::append(common, "t", event, fields).unwrap();
    }
    let open = log::batches(&log::read(common).to_vec()).pop().unwrap();
    assert_eq!(&open.state, state);
    let clock = Cell::new(1000.0);
    let (now, sleep) = (|| clock.get(), |s: f64| clock.set(clock.get() + s));
    let hand_ins = std::collections::BTreeSet::new;
    let mut resume = |_: &log::Batch, _: &[String]| Ok(());
    let steps = Cell::new(0);
    let mut step = || {
        steps.set(steps.get() + 1);
        if steps.get() == 6 {
            let fields = json!({"batch": "lane-5", "landed": [], "ejected": []});
            log::append(common, "t", "landed", &fields)?;
        }
        Ok(false)
    };
    let unmoved = || None;
    let mut run = Run {
        common,
        pid: 21,
        idle_s: 30.0,
        poll_s: 10.0,
        now: &now,
        sleep: &sleep,
        hand_ins: &hand_ins,
        resume: &mut resume,
        step: &mut step,
        built: "",
        moved: &unmoved,
    };
    assert_eq!(work(&mut run).unwrap(), "idle");
    (clock.get(), steps.get())
}

#[test]
fn a_batch_awaiting_its_tier_review_keeps_the_runner_until_it_closes() {
    let dir = l7r_gate_core::ci::fixtures::scratch("lane-held-review");
    let owed = json!({"batch": "lane-5", "line": "waits", l7r_shared::lane_log::REVIEW_FIELD: "/r/lane-5.md"});
    let (stopped, steps) = held_until_landed(dir.path(), &[("owed", owed)], &BatchState::Reviewing);
    // held to the tick that landed it (t = 1050), idle 30 s after the tick before it: 1070, not 1030
    assert!((stopped - 1070.0).abs() < 1e-9, "stopped at {stopped}");
    assert_eq!(steps, 8);
}

#[test]
fn a_batch_awaiting_its_fix_up_keeps_the_runner_until_it_closes() {
    let dir = l7r_gate_core::ci::fixtures::scratch("lane-held-fixup");
    let asked = json!({"batch": "lane-5", "n": 1, "repair": "r1", "units": ["u lint"]});
    let (stopped, steps) = held_until_landed(dir.path(), &[("fixup", asked)], &BatchState::Fixing);
    assert!((stopped - 1070.0).abs() < 1e-9, "stopped at {stopped}");
    assert_eq!(steps, 8);
}
