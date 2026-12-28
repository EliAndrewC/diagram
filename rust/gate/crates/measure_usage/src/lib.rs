// The log of what each finished task cost in tokens and in the week's percentage, and its report (`make task-time-turns-and-tokens`). It
// is a crate of its own because the sampler writes the log, and it reads neither the task times nor the sampler.

pub mod measure;

use l7r_gate_core::Reply;

// the git in memory its tests ask through `l7r_git_seam` (S2363)
#[cfg(test)]
use l7r_held_git as _;
