// The check bundles: what a check's agent reads, copied out of the repository (`record check-bundle`, `record modal-bundle`), with the
// earlier rounds of the check; and the round marks, which the arbiter's bundle reads too.

// The record's tools of this crate, beside those of the owed crate, so that both are reached by one path.
pub mod record {
    pub use l7r_gate_owed::record::*;
    pub mod bundle;
    pub mod helpers;
}

// The round marks: what each review round of a unit left. `arbiter bundle` reads them, and the check bundles do too.
pub mod arbiter {
    pub mod bundle {
        pub mod marks;
    }
}

#[cfg(test)]
use l7r_gate_core::checks;
use l7r_gate_core::{difflib, measure, Reply};

// the git in memory its tests ask through `l7r_git_seam` (S2363)
#[cfg(test)]
use l7r_held_git as _;
