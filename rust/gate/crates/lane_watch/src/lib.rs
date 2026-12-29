// What wakes the coordinating session: `make lane-wait` ([`wake`]) and the coordinator's watchdog ([`watchdog`]); beside them the counts
// that the GM's complaints are judged by ([`turns`], [`passed_over`]).

pub mod passed_over;
mod real;
pub mod turns;
pub mod wake;
pub mod watchdog;

use l7r_gate_lane_base::{
    ask, batch_ref, gate, git, hold, lines, locks, log, repairs, supervised, tier, waiting,
};
use l7r_gate_lane_dispatch::{dispatch, moves, offer, project_work};

// the git in memory its tests ask through `l7r_git_seam` (S2363)
#[cfg(test)]
use l7r_held_git as _;
