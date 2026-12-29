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

use karo_gate_core::Reply;
use karo_gate_task_base::run_held;
#[cfg(any(test, feature = "testkit"))]
use karo_gate_task_base::testkit as tests;
use karo_gate_task_base::{
    common_text, git, git_command, git_out, now_secs, reply, unstarted, utc_text, write_file,
};

// the git in memory its tests ask through `karo_git_seam` (S2363)
#[cfg(test)]
use karo_held_git as _;
