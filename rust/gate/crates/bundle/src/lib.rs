// The check bundles: what a check's agent reads, copied out of the repository (`record check-bundle`, `record modal-bundle`), with the
// earlier rounds of the check. The round marks they show are `karo_gate_round_marks`, any review's.

// The record's tools of this crate, beside those of the owed crate, so that both are reached by one path.
pub mod record {
    pub use l7r_gate_owed::record::*;
    pub mod bundle;
    pub mod helpers;
}

#[cfg(test)]
use karo_gate_core::checks;
use karo_gate_core::{difflib, Reply};

// the git in memory its tests ask through `karo_git_seam` (S2363)
#[cfg(test)]
use karo_held_git as _;
