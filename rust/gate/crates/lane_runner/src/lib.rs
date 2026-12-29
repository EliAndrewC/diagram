// The runners' processes: the lane's runner ([`runner`]), the correctness tier's (`runner::check`) and the supervisor each runs
// under (`runner::supervise`).
// NAMES MAIN: the validation tier, which lands develop on main

pub mod runner;

use karo_gate_lane_base::{
    ask, check_lock, clone_of, gate, git, hold, locks, log, probe, supervised, tier, tree_lock,
    waiting,
};
use karo_gate_lane_batch::{built, left, lock_wait, run};
use karo_gate_lane_dispatch::{dispatch, moves};
use karo_gate_lane_tier::snapshot;

// the git in memory its tests ask through `karo_git_seam` (S2363)
#[cfg(test)]
use karo_held_git as _;
