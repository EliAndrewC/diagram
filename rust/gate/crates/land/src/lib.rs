// The landing's command line (497 T92: what stood here is the crates `land_base`, `land_carry`, `land_filing`, `land_run` and
// `land_hand_in`): `l7r-gate land` and its verbs, and the lane's flow test's doors. A reader of one piece names its crate, never this one.

mod doors;
pub mod lane_door;
pub mod verbs;

pub use doors::{hand_in_with, land_with};

use std::path::Path;

use l7r_gate_core::Reply;
use l7r_gate_land_run::{HandHold, NoHold};

// `l7r-gate land <args>` from `cwd`, no hold placed.
#[must_use]
pub fn cli(args: &[String], cwd: &Path) -> Reply {
    cli_held(args, cwd, &NoHold)
}

// [`cli`], a hand landing placing and lifting the lane's hold through `hold` (461 T160, `land_run`'s `route`): the binary's.
#[must_use]
pub fn cli_held(args: &[String], cwd: &Path, hold: &dyn HandHold) -> Reply {
    // a verb that is not a landing ([`verbs`], 477 T89): what stands unfinished, a carry, a hand-in, a merge driver, a filing (the
    // clone's, or the pages tree's at its queue's end, 477 T88), a base
    verbs::dispatch(args, cwd, hold).unwrap_or_else(|| l7r_gate_land_run::cli_held(args, cwd, hold))
}

#[cfg(test)]
mod tests;
