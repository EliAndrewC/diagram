// What a task's and a gate run's time went to: the readers behind `measure task-time`, `where-time`, `feature-report` and their like, the
// event lines they read, and the sampler. They are a crate of their own because compiling them together with `l7r_gate_measure` took too
// much memory. That crate re-exports these modules and holds the command line.

pub mod measure;

#[cfg(test)]
use l7r_gate_core::write_executable;
use l7r_gate_core::Reply;
#[cfg(test)]
use l7r_gate_tree::checks;

#[cfg(test)]
pub(crate) mod layout_world;
