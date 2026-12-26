// What a task verb asks of the landing lane, named as the trait [`LaneSteps`], so that neither this crate nor the task program built on
// it names a lane crate: a task program that held the lane would hold about nine tenths of the gate's lines. `l7r-gate`, which does hold
// the lane, hands in the lane's own steps (`rust/gate/programs/lane/src/lane_steps.rs`); the task program hands in its own way to reach
// them (`rust/gate/programs/task/src/lib.rs`).

use std::path::Path;

use l7r_gate_core::Reply;
use l7r_queue::builder_queue::memo::Scope;

// What a task verb asks of the lane.
pub trait LaneSteps {
    // Before `make builder-next`: closes each owed repair whose change origin/main already holds, so that it is never named. Whether it
    // closed one, which writes to the logs, or may have: a reading of them made before is then stale.
    fn before_next(&self, cwd: &Path) -> bool;
    // `make task-add`: a filing in the coordinator's tree at `staged` is committed alone and filed onto `staging` at once.
    fn task_add(&self, args: &[String], cwd: &Path) -> Reply;
    // After the verb answered `done`: a run list set at `run-dispatch=runner` starts the lane's runner where none lives, as a hand-in
    // does; in every other case `done` comes back as it was.
    fn after_verb(&self, verb: &str, done: Reply, cwd: &Path) -> Reply;
}

// The task crate's verb `verb` from `cwd`, the lane asked through `lane`: before `builder-next` its close is asked, `task-add` is the
// lane's filing, every other verb is the task crate's [`crate::cli`], and each reply goes through the lane's after-step. The close and the
// ranking after it read the lane's and the pool's logs once between them, unless the close wrote to them.
#[must_use]
pub fn verb(verb: &str, args: &[String], cwd: &Path, lane: &dyn LaneSteps) -> Reply {
    let next = verb == "builder-next";
    let shared = next.then(Scope::begin);
    let closed = next && lane.before_next(cwd);
    let shared = shared.filter(|_| !closed);
    let reply = if verb == "task-add" {
        lane.task_add(args, cwd)
    } else {
        crate::cli(verb, args, cwd)
    };
    drop(shared); // the after-step may write a log
    lane.after_verb(verb, reply, cwd)
}

#[cfg(test)]
mod tests;
