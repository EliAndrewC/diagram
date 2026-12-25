// The review ledger, a module for each part: its command lines (`ledger`), the row every check's pass owes in it (`ledger_passes`), what
// it says of each check (`census`) and of each reviewer (`calibration`); and the generated part of the modal checks' agent files
// (`agent_sync`).
//
// The names every module reads by `super::` - `reply`, `py_path`, the commit lock and the rest - are `l7r_gate_reviews`', read here and
// re-exported to no crate.

pub mod agent_sync;
pub mod calibration;
pub mod census;
pub mod ledger;
pub mod ledger_passes;

use l7r_gate_reviews::reviews::*;

#[cfg(test)]
use l7r_gate_review_worlds as tests;
