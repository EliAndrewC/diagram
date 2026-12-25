// The review ledger, and what it says of each check and each reviewer.

pub mod reviews;

#[cfg(test)]
use l7r_gate_review_worlds as layout_world;

use l7r_gate_core::{record, Reply};
