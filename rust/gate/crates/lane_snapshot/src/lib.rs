// The lane's batch step - a batch formed ([`run::step`]), a resumed one run again ([`run::resume`]), a fix-up's and a review's poll
// - and the snapshot batch that carries `develop` to main ([`run::snapshot`]). Both work over the run that `karo_gate_lane_batch`
// holds. That run's modules are read here by the paths they have there (`crate::run::<module>`), so a module moved between the two
// crates changes only the crate's name in its paths.
// NAMES MAIN: the validation tier, which lands develop on main

pub mod run;

use karo_gate_lane_base::{
    ask, attribute, bisect, lines, log, place, repairs, tier, tree_lock, tripwire,
};
use karo_gate_lane_batch::{batch, fixup_carry, left};
use karo_gate_lane_dispatch::{dispatch, moot, review};
use karo_gate_lane_tier::snapshot;
// read by the tests alone
#[cfg(test)]
use karo_gate_lane_dispatch::moves;

// the git in memory its tests ask through `karo_git_seam` (S2363)
#[cfg(test)]
use karo_held_git as _;
