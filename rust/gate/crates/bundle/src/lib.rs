// The check bundles: what a check's agent reads, copied out of the repository (`record check-bundle`, `record modal-bundle`), with the
// earlier rounds of the check. The round marks they show are `l7r_gate_round_marks`, any review's.

// The record's tools of this crate, beside those of the owed crate, so that both are reached by one path.
pub mod record {
    pub use l7r_gate_owed::record::*;
    pub mod bundle;
    pub mod helpers;
}

#[cfg(test)]
use l7r_gate_core::checks;
use l7r_gate_core::{difflib, Reply};

// the git in memory its tests ask through `l7r_git_seam` (S2363)
#[cfg(test)]
use l7r_held_git as _;
