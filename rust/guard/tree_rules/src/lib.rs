// The guards on what a call writes or reads in the tree: the records, the research, the branches, the discards. `karo_guard` holds
// every guard's place in the fixed order.

pub mod guards;

// the git in memory its tests ask through `karo_git_seam` (S2363)
#[cfg(test)]
use karo_held_git as _;
