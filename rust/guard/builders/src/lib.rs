// The guards on the builders and the pool that holds them: a builder's writes, reads, checks and stop, and the coordinator's Stop over an
// idle pool or a stalled lane. `l7r_guard` holds every guard's place in the fixed order.

pub mod guards;

// the git in memory its tests ask through `l7r_git_seam` (S2363)
#[cfg(test)]
use l7r_held_git as _;
