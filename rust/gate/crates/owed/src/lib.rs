// Which record checks a delta owes and what answered them (`record record-owed`, `modal-owed`, `entry-owed`, `translation-owed`,
// `modal-triage`), with three small verbs (`edit-route`, which a guard calls, `moved-only` and `americanize`).

// This crate's own record modules, under one path with the shared record helpers of the core.
pub mod record {
    pub use l7r_gate_core::record::*;
    pub mod delta;
    pub mod entry;
    pub mod history;
    pub mod leaves;
    pub mod modals;
    pub mod owed;
    pub mod translation;
    pub mod triage;
}

use l7r_gate_core::{checks, checks_door, logs, Reply};

#[cfg(test)]
mod item_relabel;
