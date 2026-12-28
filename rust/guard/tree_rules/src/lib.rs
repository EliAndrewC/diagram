// The guards on what a call writes or reads in the tree: the records, the research, the branches, the discards. `l7r_guard` holds
// every guard's place in the fixed order.

pub mod guards;

// the git in memory its tests ask through `l7r_git_seam` (S2363)
#[cfg(test)]
use l7r_held_git as _;
