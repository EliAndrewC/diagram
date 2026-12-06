//! The research record's tools (feature 449 T79-T81, T87-T88): `l7r-gate record <verb>` - `canon`, `money-conversions`, `found`,
//! `fragment-move`, `stale-terms`, `merge-answers` here, and the dispatch to the verbs of the owed, bundle, downloads and trials crates.

pub mod record;

#[cfg(test)]
pub(crate) mod layout_world;

use l7r_gate_core::{checks, cohort, difflib, logs, measure, Reply};
