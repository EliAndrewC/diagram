// The guards that judge the call itself: the command's shape and spelling, the make-only rule, the waits, the guard files, a write
// under a running gate, a builder past its context. `l7r_guard` holds every guard's place in the fixed order.

pub mod guards;

// the git in memory its tests ask through `l7r_git_seam` (S2363)
#[cfg(test)]
use l7r_held_git as _;
