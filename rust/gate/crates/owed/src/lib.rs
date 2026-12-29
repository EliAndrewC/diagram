// Which record checks a delta owes and what answered them (`record record-owed`, `modal-owed`, `translation-owed`,
// `modal-triage`), with three small verbs (`edit-route`, which a guard calls, `moved-only` and `americanize`).

// This crate's own record modules, under one path with the shared record helpers of the core.
pub mod record {
    pub use l7r_gate_core::record::*;
    pub mod delta;
    pub mod history;
    pub mod leaves;
    pub mod modals;
    pub mod owed;
    pub mod translation;
    pub mod triage;
}

pub mod answer_code;

use l7r_gate_core::{checks, checks_door, logs, Reply};

// the git in memory its tests ask through `l7r_git_seam` (S2363)
#[cfg(test)]
use l7r_held_git as _;

#[cfg(test)]
mod item_relabel;
