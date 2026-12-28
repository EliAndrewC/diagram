// What a task's time went to: `make task-time` and the reports made of it (`make task-progress`, `make measure-compare`), `make figures`,
// `make spent` and `make prompt-head`. What it reads of the event lines and of where-time is the crate `measure_where`'s, below it, and
// the usage log and the sampler are crates beside it that read none of this one.

pub mod measure;

#[cfg(test)]
use l7r_gate_core::ci::layout_world;
#[cfg(test)]
use l7r_gate_core::write_executable;
use l7r_gate_core::Reply;
#[cfg(test)]
use l7r_gate_tree::checks;

// the git in memory its tests ask through `l7r_git_seam` (S2363)
#[cfg(test)]
use l7r_held_git as _;
