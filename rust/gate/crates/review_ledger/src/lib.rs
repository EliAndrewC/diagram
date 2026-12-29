// The review ledger, and what it says of each check and each reviewer.

pub mod reviews;

#[cfg(test)]
use karo_gate_review_worlds as layout_world;

use karo_gate_core::{record, Reply};

// the git in memory its tests ask through `karo_git_seam` (S2363)
#[cfg(test)]
use karo_held_git as _;
