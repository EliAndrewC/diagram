// The guards on what the session says and owes the GM: its questions, its promises, the owed list, and the coordinator's calls a wake.
// `karo_guard` holds every guard's place in the fixed order.

pub mod guards;

// the git in memory its tests ask through `karo_git_seam` (S2363)
#[cfg(test)]
use karo_held_git as _;
