// The guards on the builders and the pool that holds them: a builder's writes, reads, checks and stop, and the coordinator's Stop over an
// idle pool or a stalled lane. `karo_guard` holds every guard's place in the fixed order.

pub mod guards;

// the git in memory its tests ask through `karo_git_seam` (S2363)
#[cfg(test)]
use karo_held_git as _;
