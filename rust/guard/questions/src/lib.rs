// The guards on what the session says and owes the GM: its questions, its promises, the owed list, and the coordinator's calls a wake.
// `l7r_guard` holds every guard's place in the fixed order.

pub mod guards;

// the git in memory its tests ask through `l7r_git_seam` (S2363)
#[cfg(test)]
use l7r_held_git as _;
