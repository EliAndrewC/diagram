// The round arbiter: its rulings and tripwires (`karo-gate arbiter ...`), its bundle (`arbiter bundle`), and `checks-close`, which
// `make check-closed` runs.

pub mod arbiter;
pub mod checks_door;

#[cfg(test)]
use karo_gate_core::checks;
use karo_gate_core::{record, Reply};
use karo_gate_plan::plan;
use karo_gate_reviews::reviews;

// the git in memory its tests ask through `karo_git_seam` (S2363)
#[cfg(test)]
use karo_held_git as _;
