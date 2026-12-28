// The review ledger, and what it says of each check and each reviewer.

pub mod reviews;

#[cfg(test)]
use l7r_gate_review_worlds as layout_world;

use l7r_gate_core::{record, Reply};

// the git in memory its tests ask through `l7r_git_seam` (S2363)
#[cfg(test)]
use l7r_held_git as _;
