// What the sessions, their hooks and the reviews cost: the event log's lines, the files the builders read, the step-back bundle, each
// yield and turn report, the handover, and the waves' and the fresh agents' tallies. `l7r_gate_measure` re-exports each module and keeps
// the command line.

pub mod measure;

use l7r_gate_cohort::cohort;
#[cfg(test)]
use l7r_gate_core::ci::layout_world;
use l7r_gate_core::Reply;
use l7r_gate_tree::checks;

// the git in memory its tests ask through `l7r_git_seam` (S2363)
#[cfg(test)]
use l7r_held_git as _;
