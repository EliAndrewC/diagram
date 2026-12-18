// What `make pool-run` starts (494 T35, moved here from the run list's own module, `lane_dispatch/src/dispatch/run.rs`): that crate
// starts agents, and only this one, above the runner's, starts the runner.

use std::path::Path;

use l7r_gate_core::Reply;

use crate::locks::START_WAIT_S;
use crate::runner;

// THE RUNNER STARTED BY `make pool-run` (477 T420, T416's follow-up): the run list's sweep (`dispatch::run`) runs only in the lane's runner, which a hand-in
// starts (`crate::runner::on_hand_in`) and [`crate::locks::LANE_IDLE_S`] ends an hour after the last - so a run list set over
// idle trees with no runner alive started nothing until the session briefed a task by hand. `verb` the task verb that answered
// `done` from `cwd`: a `pool-run` that succeeded and leaves a run list standing, where the `run-dispatch` knob is `runner` and the
// lane serves hand-ins (`origin` or `staged`, as the hand-in's start asks; at `clone` the coordinator lands by hand), starts the
// runner as a hand-in does, its line after the verb's; any other verb or case is `done` unchanged, and the start's failure (a
// hold, a build) is said without changing the verb's exit. `make builder-done ALREADY_BUILT=` needs nothing here: it is `l7r-gate
// land --hand-in`, whose success starts the runner already (the binary's `land_or_hand_in`). PROCESS: `POOL_TREES_KEPT_BUSY`
// PROCESS: `POOL_TREES_KEPT_BUSY.runner_dispatches`
#[must_use]
pub fn after_verb(verb: &str, mut done: Reply, cwd: &Path, exe: &Path) -> Reply {
    if verb != "pool-run" || done.code != 0 {
        return done;
    }
    let Ok(Some(common)) = crate::git::common_dir(cwd) else {
        return done;
    };
    let serves = l7r_shared::lane_wake::serves_hand_ins(&l7r_shared::tiers::hand_in_base(&common));
    if !(serves
        && l7r_shared::tiers::run_dispatches(&common)
        && l7r_shared::pool_hold::run::read(&common).is_some())
    {
        return done;
    }
    let exe = runner::runner_exe(&common, exe);
    let started = runner::start(&common, &exe, "setsid", START_WAIT_S);
    done.stdout += &started.stdout;
    done.stderr += &started.stderr;
    done
}

#[cfg(test)]
mod tests;
