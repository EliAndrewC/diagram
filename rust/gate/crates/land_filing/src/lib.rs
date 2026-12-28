// The filings onto `staging` and `develop`: see `Cargo.toml`.

pub mod fast_track;
pub mod file_staged;
pub mod guides;
pub mod process_refs;
pub mod step_judged;
mod tree_edit;

#[cfg(test)]
use l7r_gate_land_base::testkit::{self as tests, held};
use l7r_gate_land_base::{
    branches, common_dir, io, lay, must, scratch_tree, taken_ids, unfinished,
};
use l7r_gate_land_carry::{carry, take_main};

// the git in memory its tests ask through `l7r_git_seam` (S2363)
#[cfg(test)]
use l7r_held_git as _;
