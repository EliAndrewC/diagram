// The memory and load sampler (`make sampler-start`, `make sampler-report`), which also steps the builder count. It is a crate of its own
// because the `measure` command line alone runs it.

pub mod measure;

#[cfg(test)]
use l7r_gate_core::ci::layout_world;
use l7r_gate_core::Reply;

// the git in memory its tests ask through `l7r_git_seam` (S2363)
#[cfg(test)]
use l7r_held_git as _;
