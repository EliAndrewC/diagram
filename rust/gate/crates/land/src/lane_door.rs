// THE LANE'S DOOR (499 T37, step 1 of the split 499 T31 measured): what `l7r-gate land` and `l7r-gate tick` ask of the landing
// lane, named here as [`LaneSteps`] so this crate, and a land program built on it, never names a lane crate. The binary hands
// in the lane's own steps (`rust/gate/programs/lane/src/lane_steps.rs`); a program built without the lane hands in its own way to reach them
// (499 T38). Before this, the binary's `land_or_hand_in` called the lane crates in place, so a land program cut from it held the
// lane: 89% of `l7r-gate`'s lines (`docs/records/measurements/2026-12-20/499-t31-gate-split/results.md`).

use std::path::Path;
use std::time::SystemTime;

use l7r_base::builder_pool::Base;
use l7r_gate_core::Reply;
use l7r_gate_land_hand_in::{followed_base, lane_started, onto_staging_asked};
use l7r_gate_land_run::HandHold;

// A landing run under a hold: [`crate::cli_held`]'s shape.
pub type HeldLanding<'a> = dyn Fn(&[String], &Path, &dyn HandHold) -> Reply + 'a;

// What a landing or a hand-in asks of the lane.
pub trait LaneSteps {
    // The landing `land` run with the lane's hand hold (461 T160): placed and lifted by a hand landing, its release starting the
    // lane's runner as `make lane-release` does.
    fn held(&self, args: &[String], cwd: &Path, land: &HeldLanding<'_>) -> Reply;
    // Whether the lane serves hand-ins at the hand-in's base `base` (461 T22, T130): `origin` and `staged` do.
    fn serves_hand_ins(&self, base: &Result<Base, String>) -> bool;
    // After a hand-in (plan D2): the lane's runner started where `serves`, the start's lines after `done`'s.
    fn on_hand_in(&self, args: &[String], done: Reply, serves: bool, cwd: &Path) -> Reply;
    // After a hand-in or a filing at `staged` (461 T133, plan D17 step 5): the correctness tier's runner started too.
    fn on_hand_in_check_tier(
        &self,
        args: &[String],
        done: Reply,
        staged: bool,
        cwd: &Path,
    ) -> Reply;
}

// `l7r-gate land <args>` from `cwd`, the lane asked through `lane`; a hand-in that succeeded starts the lane's runner where the
// lane serves hand-ins (feature 461 T12, plan D2; T130, plan D17).
#[must_use]
pub fn land_or_hand_in(args: &[String], cwd: &Path, lane: &dyn LaneSteps) -> Reply {
    // the land crate's reading of the base the hand-in goes to (461 T22; the clone's switch record since T130; a tree started at
    // `develop` onto `staging` whatever the knob says, 464 T40), read before the hand-in releases the tree, so the hand-in and its
    // runner start agree: `origin` and `staged` start it, `clone` and a refused value do not
    let base = followed_base(args, cwd);
    // a hand landing places and lifts the lane's hold itself (461 T160)
    let done = lane.held(args, cwd, &crate::cli_held);
    // 494 T56: a tree only brought onto `staging` handed nothing in, so no runner starts
    let var = |k: &str| std::env::var(k).unwrap_or_default();
    let handed = !onto_staging_asked(args, &var);
    let serves = handed && lane.serves_hand_ins(&base);
    let staged = handed && matches!(base, Ok(Base::Staged));
    // the runner start timed as the hand-in's `lane-start` Phase line (feature 462 T586, the land crate's `phase.rs`)
    let (began, started) = (SystemTime::now(), done.code == 0 && serves);
    let reply = lane.on_hand_in(args, done, serves, cwd);
    // 461 T133, plan D17 step 5: at `staged` the correctness tier's runner too (461 T135)
    let reply = lane.on_hand_in_check_tier(args, reply, staged, cwd);
    lane_started(args, cwd, began, started);
    reply
}

#[cfg(test)]
mod tests;
