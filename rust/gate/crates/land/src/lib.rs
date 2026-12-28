// The landing's command line: `l7r-gate land` and its verbs, and the doors of the lane's flow test. The work is in the crates
// `land_base`, `land_carry`, `land_filing`, `land_run` and `land_hand_in`; one that needs a piece of it names that crate, never this.

mod doors;
pub mod lane_door;
pub mod verbs;

pub use doors::{hand_in_held, hand_in_with, land_with};
pub use l7r_gate_land_hand_in::hand_in::foreseen::cli as meets_staging;

use std::path::Path;

use l7r_gate_core::Reply;
use l7r_gate_land_run::{HandHold, NoHold};

// `l7r-gate land <args>` from `cwd`, no hold placed.
#[must_use]
pub fn cli(args: &[String], cwd: &Path) -> Reply {
    cli_held(args, cwd, &NoHold)
}

// [`cli`], a landing by hand placing and lifting the lane's hold through `hold`.
#[must_use]
pub fn cli_held(args: &[String], cwd: &Path, hold: &dyn HandHold) -> Reply {
    verbs::dispatch(args, cwd, hold).unwrap_or_else(|| l7r_gate_land_run::cli_held(args, cwd, hold))
}

// the git in memory its tests ask through `l7r_git_seam` (S2363)
#[cfg(test)]
use l7r_held_git as _;

#[cfg(test)]
mod tests;
