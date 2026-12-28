// The research record's tools, `l7r-gate record <verb>`: the verbs kept in this crate, and the dispatch to the crates that hold
// the others.

pub mod record;

// the git in memory its tests ask through `l7r_git_seam` (S2363)
#[cfg(test)]
use l7r_held_git as _;

#[cfg(test)]
pub(crate) mod layout_world;

use l7r_gate_core::{checks, cohort, difflib, logs, measure, Reply};
