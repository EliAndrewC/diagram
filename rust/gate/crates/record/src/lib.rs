// The research record's tools, `karo-gate record <verb>`: the verbs kept in this crate, and the dispatch to the crates that hold
// the others.

pub mod record;

// the git in memory its tests ask through `karo_git_seam` (S2363)
#[cfg(test)]
use karo_held_git as _;

#[cfg(test)]
pub(crate) mod layout_world;

use karo_gate_core::{checks, cohort, logs, Reply};
