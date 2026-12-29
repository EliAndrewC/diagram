// The wait for an agent's reply, `karo-gate reviews wait-reply`. A crate of its own because over half of the changes made to `reviews` were
// to this wait alone, and each rebuilt every crate built on `reviews`.

pub mod wait_reply;

// the git in memory its tests ask through `karo_git_seam` (S2363)
#[cfg(test)]
use karo_held_git as _;
