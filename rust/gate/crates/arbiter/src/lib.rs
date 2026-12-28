// The round arbiter: its rulings and tripwires (`l7r-gate arbiter ...`), its bundle (`arbiter bundle`), and `checks-close`, which
// `make check-closed` runs.

pub mod arbiter;
pub mod checks_door;

use l7r_gate_bundle::record;
use l7r_gate_claims::claims;
use l7r_gate_cohort::cohort;
#[cfg(test)]
use l7r_gate_core::checks;
use l7r_gate_core::Reply;
use l7r_gate_plan::plan;
use l7r_gate_reviews::reviews;

// the git in memory its tests ask through `l7r_git_seam` (S2363)
#[cfg(test)]
use l7r_held_git as _;
