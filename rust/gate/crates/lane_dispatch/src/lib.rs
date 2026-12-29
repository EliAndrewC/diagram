// What the lane starts and settles: the agents it dispatches ([`dispatch`]), the pick a free tree would be offered ([`offer`]),
// the sweep between batches ([`moves`]), a repair answered moot ([`moot`]) and the tier review's bundle and record ([`review`]).
// Starting the runner itself belongs to the `lane_runner` crate, which depends on this one.

pub mod dispatch;
pub mod moot;
pub mod moves;
pub mod offer;
pub mod project_work;
pub mod review;
pub mod spec_cycle;

use karo_gate_lane_base::{ask, gate, git, lines, locks, log, repairs, ruling, supervised, tier};

// the git in memory its tests ask through `karo_git_seam` (S2363)
#[cfg(test)]
use karo_held_git as _;
