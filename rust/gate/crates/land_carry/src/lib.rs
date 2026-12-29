// Carries a builder's commit onto a tree, takes main into `staging`, and takes a landed change back out.

pub mod carry;
pub mod eject_revert;
pub mod folded;
pub mod keep;
pub mod pull_archive;
pub mod take_main;

pub use carry::{pick_copy, tasks_md, tasks_union};

#[cfg(test)]
use karo_gate_land_base::testkit as tests;
#[cfg(test)]
use karo_gate_land_base::testkit::held;
use karo_gate_land_base::{
    branches, common_dir, ended_fixup, index_lock, io, run_target, unfinished,
};
