// The text checks and the spec lint: `l7r-gate check <name> ...` (`checks.rs`).

pub mod checks;

use l7r_gate_core::Reply;
use l7r_gate_tree::{measure, stamp};

// the git in memory its tests ask through `l7r_git_seam` (S2363)
#[cfg(test)]
use l7r_held_git as _;
