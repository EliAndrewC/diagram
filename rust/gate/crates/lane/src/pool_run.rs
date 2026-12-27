// What `make pool-run` and `make designate` start. It is here and not with the run list's own module
// (`rust/gate/crates/lane_dispatch/src/dispatch/run.rs`), because only this crate stands above the runner's and can start the
// runner.

use std::path::Path;

use l7r_gate_core::Reply;

use crate::asks::{Asks, Programs};
use crate::locks::START_WAIT_S;
use crate::runner;

// `done`, the answer of the task verb `verb` run from `cwd`, with the runner started where a `pool-run` or a `designate` succeeded. Only the
// lane's runner sweeps the run list, a hand-in starts it, and it ends by itself when idle ([`crate::locks::LANE_IDLE_S`]).
// Without this, a run list set while no runner is alive would start nothing until someone briefed a task by hand.
//
// The runner is started as a hand-in starts it, and only where a run list stands, the `run-dispatch` knob is `runner` and the
// lane serves hand-ins (under the hand-in base `clone` the coordinator lands by hand). What the start says follows the verb's
// own words, and its failure does not change the verb's exit. `make builder-done ALREADY_BUILT=` needs nothing here:
// it is `l7r-gate land --hand-in`, whose success starts the runner already (the binary's `land_or_hand_in`). PROCESS: `POOL_TREES_KEPT_BUSY`
// PROCESS: `POOL_TREES_KEPT_BUSY.runner_dispatches`
#[must_use]
pub fn after_verb(verb: &str, done: Reply, cwd: &Path, exe: &Path) -> Reply {
    after_in(verb, done, exe, &Programs(cwd))
}

// [`after_verb`] in the clone `asks` names.
fn after_in(verb: &str, mut done: Reply, exe: &Path, asks: &dyn Asks) -> Reply {
    if !["pool-run", "designate"].contains(&verb) || done.code != 0 {
        return done;
    }
    let Ok(Some(common)) = asks.clone_dir() else {
        return done;
    };
    let serves =
        l7r_lane::lane_wake::serves_hand_ins(&l7r_lane_facts::knobs::hand_in_base(&common));
    if !(serves
        && l7r_lane::tiers::run_dispatches(&common)
        // a pause that stands beside designated work keeps it unworked, so it starts no runner
        && (verb == "pool-run" || l7r_lane::pool_hold::paused(&common).is_none())
        && l7r_lane::pool_hold::run::read(&common).is_some())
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
