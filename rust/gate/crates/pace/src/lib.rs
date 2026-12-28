// The look at finished tasks ([`pace`]): `make pace`, `make pace-report`, `make pace-answered`.

pub mod pace;

// the git in memory its tests ask through `l7r_git_seam` (S2363)
#[cfg(test)]
use l7r_held_git as _;
