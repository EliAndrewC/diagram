// The batch's run: a batch formed ([`batch`]), run, attributed and landed ([`run`]), and halved ([`halve`]); its changes still to
// run ([`left`]); a change of it asked ejected by hand ([`eject_ask`]); its fix-up carried ([`fixup_carry`]); the tool that the
// lane's tree builds ([`built`]); and a step's wait on a lock, said ([`lock_wait`]). The step that drives the run, and the snapshot
// batch, are in `rust/gate/crates/lane_snapshot`.
// NAMES MAIN: the validation tier, which lands develop on main

pub mod batch;
pub mod built;
pub mod eject_ask;
pub mod fixup_carry;
pub mod halve;
pub mod left;
pub mod lock_wait;
pub mod run;

use karo_gate_lane_base::{
    ask, attribute, batch_ref, drive, lines, locks, log, place, repairs, ruling, tier, tripwire,
};
use karo_gate_lane_dispatch::{dispatch, moot, moves};
use karo_gate_lane_tier::snapshot;

// the git in memory its tests ask through `karo_git_seam` (S2363)
#[cfg(test)]
use karo_held_git as _;

#[cfg(test)]
mod tests;
