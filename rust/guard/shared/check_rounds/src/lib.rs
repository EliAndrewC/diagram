// The record checks in flight, their rounds and replies, and the round arbiter's owed triggers.

pub mod checks;

// the git in memory its tests ask through `karo_git_seam` (S2363)
#[cfg(test)]
use karo_held_git as _;
