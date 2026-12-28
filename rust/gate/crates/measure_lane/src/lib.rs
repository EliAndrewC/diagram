// What the lane, the builder pool and their builds did over a window, such as the compiler census, the fix-ups' runs and the build slots'
// holders, and what splitting a crate buys. `l7r_gate_measure` re-exports the modules and holds their command line.

pub mod measure;

#[cfg(test)]
use l7r_gate_core::ci::layout_world;
use l7r_gate_core::Reply;
#[cfg(test)]
use l7r_gate_tree::checks;

// the git in memory its tests ask through `l7r_git_seam` (S2363)
#[cfg(test)]
use l7r_held_git as _;
