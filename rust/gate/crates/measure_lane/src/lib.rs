// What the lane, the builder pool and their builds did over a window (494 T35, split from `l7r_gate_measure` by its module graph):
// the compiler census, the correctness snapshots' changes, the fix-ups' runs, the pool's held and idle trees, the build slots'
// holders and the tiers' counts. `l7r_gate_measure` re-exports each module under its old path and keeps the command line.

pub mod measure;

#[cfg(test)]
use l7r_gate_core::ci::layout_world;
use l7r_gate_core::Reply;
#[cfg(test)]
use l7r_gate_tree::checks;
