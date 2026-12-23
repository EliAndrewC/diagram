// THE LANE'S DOOR (499 T37, step 1 of the split 499 T31 measured): what a task verb asks of the landing lane, named here as
// [`LaneSteps`] so this crate, and a task program built on it, never names a lane crate. The binary hands in the lane's own
// steps (`rust/gate/programs/lane/src/lane_steps.rs`); a program built without the lane hands in its own way to reach them (499 T38). Before
// this, the binary's `task_verb` called the lane crates in place, so a task program cut from it held the lane: 89% of
// `l7r-gate`'s lines (`docs/records/measurements/2026-12-20/499-t31-gate-split/results.md`).

use std::path::Path;

use l7r_gate_core::Reply;

// What a task verb asks of the lane.
pub trait LaneSteps {
    // Before `make builder-next`: each owed repair whose change origin/main already holds closed (477 T115), so it is never named.
    fn before_next(&self, cwd: &Path);
    // `make task-add` (477 T542): a filing in the coordinator's tree at `staged` committed alone and filed onto `staging` at once.
    fn task_add(&self, args: &[String], cwd: &Path) -> Reply;
    // After the verb answered `done` (477 T420): a run list set at `run-dispatch=runner` starts the lane's runner where none
    // lives, as a hand-in does; `done` otherwise as it came.
    fn after_verb(&self, verb: &str, done: Reply, cwd: &Path) -> Reply;
}

// The task crate's verb `verb` from `cwd`, the lane asked through `lane`: `builder-next` asks its close first, `task-add` is the
// lane's filing, every other verb the task crate's [`crate::cli`], and each reply goes through the lane's after-step.
#[must_use]
pub fn verb(verb: &str, args: &[String], cwd: &Path, lane: &dyn LaneSteps) -> Reply {
    if verb == "builder-next" {
        lane.before_next(cwd);
    }
    let reply = if verb == "task-add" {
        lane.task_add(args, cwd)
    } else {
        crate::cli(verb, args, cwd)
    };
    lane.after_verb(verb, reply, cwd)
}

#[cfg(test)]
mod tests;
