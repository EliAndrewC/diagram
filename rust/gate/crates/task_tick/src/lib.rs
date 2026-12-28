// The tick, the starts and the wording-only check: see `Cargo.toml`.

#[cfg(test)]
use l7r_held_git as _;
pub mod own_split;
pub mod phase_sources;
mod plan_hold;
pub mod set_down;
pub mod task_start;
pub mod task_unstart;
pub mod tick;
pub mod wording;

use l7r_gate_core::Reply;
use l7r_gate_task_base::open_tasks;
use l7r_gate_task_base::{
    common_text, git, git_out, now_secs, raised, re, read_strict, reply, toplevel_or_dot, utc_text,
    write_file,
};
#[cfg(test)]
mod ask;
#[cfg(test)]
mod e2e;
#[cfg(test)]
use l7r_gate_task_base::testkit as tests;
