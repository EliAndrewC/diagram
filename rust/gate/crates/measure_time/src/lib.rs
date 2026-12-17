// What a task's and a gate's time went to (477 T703, split from `l7r_gate_measure` for compile memory: that crate's test build peaked
// at 1.14 GB of rustc, 477 T664): `measure task-time | where-time | feature-report | ...`'s readers, the event lines they read, and
// the sampler. `l7r_gate_measure` re-exports each module under its old path and keeps the command line.

pub mod measure;

#[cfg(test)]
use l7r_gate_core::write_executable;
use l7r_gate_core::Reply;
#[cfg(test)]
use l7r_gate_tree::checks;

#[cfg(test)]
pub(crate) mod layout_world;
