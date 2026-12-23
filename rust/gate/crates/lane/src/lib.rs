// The landing lane (feature 461 phase 2; plan D2, D8, D15): `l7r-gate lane`'s command line ([`lane`], `make lane`), its status segment
// ([`segment`]), the hold a hand landing places ([`hold`]), an open batch ended ([`end`]) and the runner started by `make pool-run`
// ([`pool_run`]). What they stand on is the seven crates below it (494 T35, split by the module graph; `lane_snapshot` since 499 T99):
// `lane_base`, the vocabulary every piece reads; `lane_dispatch`; `lane_watch` and `lane_tier` beside each other; `lane_batch`;
// `lane_snapshot`; `lane_runner`.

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
