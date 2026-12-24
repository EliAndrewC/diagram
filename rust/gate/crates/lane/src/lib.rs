// The landing lane's command line, `l7r-gate lane` ([`lane`], `make lane`), with its status segment ([`segment`]), the hold that
// a hand landing places ([`hold`]), the end of an open batch ([`end`]), what `make lane` says of the open detection tasks
// ([`detection`]) and of the validation switch ([`validation`]), and the runner as `make pool-run` starts it ([`pool_run`]). They
// stand on the seven crates below this one: `lane_base`, the vocabulary every piece reads; `lane_dispatch`; `lane_watch` and
// `lane_tier` beside each other; `lane_batch`; `lane_snapshot`; `lane_runner`.

mod asks;
pub mod detection;
pub mod end;
pub mod hold;
pub mod lane;
pub mod pool_run;
pub mod segment;
pub mod validation;

pub use lane::cli;

#[cfg(test)]
mod flow;

use l7r_gate_lane_base::{
    batch_ref, git, lines, locks, log, repairs, ruling, supervised, tier, tree_lock, waiting,
};
use l7r_gate_lane_batch::{built, eject_ask, fixup_carry, lock_wait, run};
use l7r_gate_lane_dispatch::{dispatch, moot, moves, review};
use l7r_gate_lane_runner::runner;
#[cfg(test)]
use l7r_gate_lane_tier::snapshot;
use l7r_gate_lane_tier::{tier_carry, tiers};
use l7r_gate_lane_watch::{wake, watchdog};
