// What `l7r-gate land` asks of the landing lane, named here as [`LaneSteps`] so that this crate, and the land program built on it,
// name none of the crates that run the lane: a land program that held those too would be built again at every edit of the lane. The
// lane program answers in process (`rust/gate/programs/lane/src/lane_steps.rs`), the land program by asking the lane program
// (`rust/gate/programs/land/src/lib.rs`).

use std::path::Path;
use std::time::SystemTime;

use l7r_gate_core::Reply;
use l7r_gate_land_hand_in::{in_lane, lane_started, onto_staging_asked};
use l7r_gate_land_run::HandHold;

// A landing run under a hold: [`crate::cli_held`]'s shape.
pub type HeldLanding<'a> = dyn Fn(&[String], &Path, &dyn HandHold) -> Reply + 'a;

// What a landing or a hand-in asks of the lane.
pub trait LaneSteps {
    // The landing `land` run with the lane's hold: a landing by hand places it and lifts it, and lifting it starts the lane's runner
    // as `make lane-release` does.
    fn held(&self, args: &[String], cwd: &Path, land: &HeldLanding<'_>) -> Reply;
    // After a hand-in: the lane's runner started where `serves` (it handed work in), the start's lines after `done`'s.
    fn on_hand_in(&self, args: &[String], done: Reply, serves: bool, cwd: &Path) -> Reply;
    // After a hand-in, a filing or a tick that succeeded, `staged` where it put work on `staging`: the correctness tier's runner started too.
    fn on_hand_in_check_tier(
        &self,
        args: &[String],
        done: Reply,
        staged: bool,
        cwd: &Path,
    ) -> Reply;
}

// `l7r-gate land <args>` from `cwd`, the lane asked through `lane`; a hand-in that put work in the lane starts the lane's runner where
// the lane serves hand-ins and no hold stands.
#[must_use]
pub fn land_or_hand_in(args: &[String], cwd: &Path, lane: &dyn LaneSteps) -> Reply {
    let done = lane.held(args, cwd, &crate::cli_held);
    // a tree that was only brought onto `staging` handed nothing in, so no runner starts
    let var = |k: &str| std::env::var(k).unwrap_or_default();
    let handed = !onto_staging_asked(args, &var);
    // the start of the runner is timed as the hand-in's `lane-start` Phase line, wherever [`LaneSteps::on_hand_in`] starts it
    let (began, started) = (SystemTime::now(), in_lane(done.code) && handed);
    let reply = lane.on_hand_in(args, done, handed, cwd);
    let reply = lane.on_hand_in_check_tier(args, reply, handed, cwd);
    lane_started(args, cwd, began, started);
    reply
}

#[cfg(test)]
mod tests;
