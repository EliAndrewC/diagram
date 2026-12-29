// The feature's hourly checkpoint (`checkpoint`), the clock of the feature's own time (`feature_clock`) and what the two read by command
// (`readings`), handed in so that a test gives the answers and starts no process.
//
// The names every module reads by `super::` - `reply`, `git`, `gitdir`, `write_json` and the rest - are `l7r_gate_reviews`', read here
// and re-exported to no crate.

pub mod checkpoint;
pub mod feature_clock;
pub mod readings;

use l7r_gate_core::{record, Reply};
use l7r_gate_reviews::reviews::*;

#[cfg(test)]
use l7r_gate_review_worlds as tests;

// the git in memory its tests ask through `l7r_git_seam` (S2363)
#[cfg(test)]
use l7r_held_git as _;
