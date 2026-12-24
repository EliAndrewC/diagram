// The log of what each finished task cost in tokens and in the week's percentage, and its report (`make task-time-turns-and-tokens`). It
// is a crate of its own because the hand-in writes the log and reads neither the task times nor the sampler.

pub mod measure;

use l7r_gate_core::Reply;
