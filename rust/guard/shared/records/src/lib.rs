// The project's records as the hooks and the gate's crates read them: the spec files and their archive, the ledger and the records beside
// them. The checks' rounds and replies are in `l7r_check_rounds`; the walk of what a command does to the tree, with the parked stages it
// reads, is in `l7r_tree_walk`.

pub mod attempts;
pub mod consulted;
pub mod features;
pub mod gm_questions;
pub mod ledger;
pub mod procedure;
pub mod records;

// the git in memory its tests ask through `l7r_git_seam` (S2363)
#[cfg(test)]
use l7r_held_git as _;
