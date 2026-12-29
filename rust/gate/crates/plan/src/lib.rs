// The plan gates: a plan's sections and blocks, what a plan owes, recording a verdict, the review bundle, the approach gate -
// `karo-gate plan <verb>`; `make tick` and `make task-start` ask it in process.

pub mod plan;

use karo_gate_core::{codeid, Reply};
use karo_gate_tree::{checks, delta, stamp};

// the git in memory its tests ask through `karo_git_seam` (S2363)
#[cfg(test)]
use karo_held_git as _;
