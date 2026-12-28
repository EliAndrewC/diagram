// The filing of tasks: `make task-add`, `make task-move`, `make task-tag` and `make task-withdraw`.

pub mod closing_report;
pub mod task_add;
pub mod task_tag;
pub mod task_withdraw;

// the git in memory its tests ask through `l7r_git_seam` (S2363)
#[cfg(test)]
use l7r_held_git as _;

#[cfg(test)]
mod held;

use l7r_gate_core::Reply;
#[cfg(test)]
use l7r_gate_task_base::testkit as tests;
use l7r_gate_task_base::{
    common_text, git, now_secs, raised, re, read_strict, reply, toplevel_or_dot, utc_text,
    write_file,
};
use l7r_gate_task_base::{insert, open_tasks, paperwork_tree};
use l7r_gate_task_brief::builder_brief;
use l7r_gate_task_tick::{task_start, tick};
use l7r_gate_task_tree::builder_tree;
#[cfg(test)]
use l7r_gate_task_tree::world;
