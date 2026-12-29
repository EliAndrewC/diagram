// The log of what each finished task cost in tokens and in the week's percentage, and its report (`make task-time-turns-and-tokens`). It
// is a crate of its own because the sampler writes the log, and it reads neither the task times nor the sampler.

pub mod measure;

use karo_gate_core::Reply;

// the git in memory its tests ask through `karo_git_seam` (S2363)
#[cfg(test)]
use karo_held_git as _;
