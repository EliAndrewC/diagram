// What the lane, the builder pool and their builds did over a window, such as the compiler census, the fix-ups' runs and the build slots'
// holders, and what splitting a crate buys. `karo_gate_measure` re-exports the modules and holds their command line.

pub mod measure;

#[cfg(test)]
use karo_gate_core::ci::layout_world;
use karo_gate_core::Reply;
#[cfg(test)]
use karo_gate_tree::checks;

// the git in memory its tests ask through `karo_git_seam` (S2363)
#[cfg(test)]
use karo_held_git as _;
