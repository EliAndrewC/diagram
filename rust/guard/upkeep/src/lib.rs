// The guards that keep the machine and the trees in order: the scratch, the disk and the build cache swept, the tree's base and holds
// said, the idle tests. `l7r_guard` holds every guard's place in the fixed order.

pub mod guards;

// the git in memory its tests ask through `l7r_git_seam` (S2363)
#[cfg(test)]
use l7r_held_git as _;
