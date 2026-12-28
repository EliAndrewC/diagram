// A builder's brief, its queue, its run list and its hand-in: see `Cargo.toml`.

pub mod builder_brief;
pub mod builder_done;
pub mod builder_queue;
pub mod feature_rank;
pub mod pool_hold;

use l7r_gate_task_base::run_held;
#[cfg(test)]
use l7r_gate_task_base::testkit as tests;
use l7r_gate_task_base::{git, git_out, now_secs, reply};
use l7r_gate_task_tree::{builder_tree, tasks_of};
#[cfg(test)]
use l7r_gate_task_tree::{told, world};
// the git in memory its tests ask through `l7r_git_seam` (S2363)
#[cfg(test)]
use l7r_held_git as _;

#[cfg(test)]
mod tree_tests;
