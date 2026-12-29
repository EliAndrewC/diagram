// The plan gates: a plan's sections and blocks, what a plan owes, recording a verdict, the review bundle, the approach gate, the
// engine-edit question - `l7r-gate plan <verb>`; `make tick` and `make task-start` ask it in process.

pub mod plan;

use l7r_gate_core::{codeid, Reply};
use l7r_gate_tree::{checks, delta, stamp};

// the git in memory its tests ask through `l7r_git_seam` (S2363)
#[cfg(test)]
use l7r_held_git as _;
