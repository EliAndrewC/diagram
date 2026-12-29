// The look at finished tasks ([`pace`]): `make pace`, `make pace-report`, `make pace-answered`.

pub mod pace;

// the git in memory its tests ask through `karo_git_seam` (S2363)
#[cfg(test)]
use karo_held_git as _;
