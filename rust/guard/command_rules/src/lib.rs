// The guards that judge the call itself: the command's shape and spelling, the make-only rule, the waits, the guard files, a write
// under a running gate, a builder past its context. `karo_guard` holds every guard's place in the fixed order.

pub mod guards;

// the git in memory its tests ask through `karo_git_seam` (S2363)
#[cfg(test)]
use karo_held_git as _;
