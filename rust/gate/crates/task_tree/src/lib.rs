// The builders' pool: see `Cargo.toml`.

pub mod builder_tree;
pub mod dones;
pub mod go;
pub mod overlap;
pub mod tasks_of;
#[cfg(any(test, feature = "testkit"))]
pub mod told;
#[cfg(any(test, feature = "testkit"))]
pub mod world;

use l7r_gate_core::Reply;
use l7r_gate_task_base::run_held;
#[cfg(any(test, feature = "testkit"))]
use l7r_gate_task_base::testkit as tests;
use l7r_gate_task_base::{
    common_text, git, git_command, git_out, now_secs, reply, unstarted, utc_text, write_file,
};

// the git in memory its tests ask through `l7r_git_seam` (S2363)
#[cfg(test)]
use l7r_held_git as _;
