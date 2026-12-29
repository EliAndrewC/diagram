// The text checks and the spec lint: `karo-gate check <name> ...` (`checks.rs`).

pub mod checks;

use karo_gate_core::Reply;
use karo_gate_tree::{measure, stamp};

// the git in memory its tests ask through `karo_git_seam` (S2363)
#[cfg(test)]
use karo_held_git as _;
