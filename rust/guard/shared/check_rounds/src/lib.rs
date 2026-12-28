// The record checks in flight, their rounds and replies, and the round arbiter's owed triggers.

pub mod checks;

// the git in memory its tests ask through `l7r_git_seam` (S2363)
#[cfg(test)]
use l7r_held_git as _;
