// The project's records as the hooks and the gate's crates read them: the spec files and their archive, the ledger and the records beside
// them. The checks' rounds and replies are in `karo_check_rounds`; the walk of what a command does to the tree, with the parked stages it
// reads, is in `karo_tree_walk`.

pub mod features;
pub mod gm_questions;
pub mod ledger;
pub mod procedure;
pub mod records;

// the git in memory its tests ask through `karo_git_seam` (S2363)
#[cfg(test)]
use karo_held_git as _;
