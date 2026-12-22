// THE STEP AND THE SNAPSHOT BATCH (499 T99, cut from `l7r_gate_lane_batch` along its module graph): the lane's batch step - a batch
// formed ([`run::step`]), a resumed one run again ([`run::resume`]), a fix-up's and a review's poll - and the develop-to-main tier's
// snapshot batch it lands ([`run::snapshot`]), over the run `l7r_gate_lane_batch` holds. The run's modules keep their paths here
// (`crate::run::<module>` reads `l7r_gate_lane_batch::run::<module>`), so a module moved between the two crates is re-pathed by its
// crate's name alone.

pub mod run;

use l7r_gate_lane_base::{
    arena, ask, attribute, bisect, lines, log, place, repairs, tier, tree_lock, tripwire,
};
use l7r_gate_lane_batch::{batch, fixup_carry, left};
use l7r_gate_lane_dispatch::{dispatch, moot, review};
use l7r_gate_lane_tier::snapshot;
// the tests' own reading
#[cfg(test)]
use l7r_gate_lane_dispatch::moves;
