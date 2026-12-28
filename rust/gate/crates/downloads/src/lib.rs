// The download list and the access tags (`l7r-gate record downloads ...`, `record access-tags ...`): what the research record still has
// to fetch, and how open each cited source is.

// The record's tools held here, beside the shared record helpers of the core.
pub mod record {
    pub use l7r_gate_core::record::*;
    pub mod access_tags;
    pub mod downloads;
}

use l7r_gate_core::{checks, cohort, difflib, logs, measure, Reply};

// the git in memory its tests ask through `l7r_git_seam` (S2363)
#[cfg(test)]
use l7r_held_git as _;
