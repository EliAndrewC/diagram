// The project's records as the hooks and the gate's crates read them (494 T40, one of the five crates `l7r_shared` was split into): the
// spec files and their archive, the ledger and the records beside them. The checks' rounds and replies are `l7r_check_rounds`, the walk
// of what a command does to the tree, with the parked stages it reads, `l7r_tree_walk` (499 T97).

pub mod attempts;
pub mod consulted;
pub mod features;
pub mod ledger;
// GUARD_EDIT_OK: feature 485 T02 - adding an operation, the procedure tag's reader (plan D1, D2)
pub mod procedure;
pub mod records;
