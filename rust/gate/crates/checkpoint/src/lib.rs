// The feature's hourly checkpoint (`checkpoint`), the clock of the feature's own time (`feature_clock`) and what the two read by command
// (`readings`), handed in so that a test gives the answers and starts no process.
//
// The names every module reads by `super::` - `reply`, `git`, `gitdir`, `write_json` and the rest - are `karo_gate_reviews`', read here
// and re-exported to no crate.

pub mod checkpoint;
pub mod feature_clock;
pub mod readings;

use karo_gate_core::{record, Reply};
use karo_gate_reviews::reviews::*;

#[cfg(test)]
use karo_gate_review_worlds as tests;

// the git in memory its tests ask through `karo_git_seam` (S2363)
#[cfg(test)]
use karo_held_git as _;
