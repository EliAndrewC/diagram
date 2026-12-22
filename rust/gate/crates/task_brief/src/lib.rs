// A builder's brief, its queue, its run list and its hand-in (497 T92): see `Cargo.toml`.

pub mod builder_brief;
pub mod builder_done;
pub mod builder_queue;
pub mod pool_hold;

use l7r_gate_task_base::run_held;
#[cfg(test)]
use l7r_gate_task_base::testkit as tests;
use l7r_gate_task_base::{git, git_command, git_out, now_secs, reply};
use l7r_gate_task_tree::{builder_tree, overlap, tasks_of};
#[cfg(test)]
use l7r_gate_task_tree::{told, world};
#[cfg(test)]
mod tree_tests;
