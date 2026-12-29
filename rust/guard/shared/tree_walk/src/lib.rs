// Where a shell command's writes land, judged through its own `cd`s, variables and subshells (`tree`).

pub mod tree;

// the git in memory its tests ask through `l7r_git_seam` (S2363)
#[cfg(test)]
use l7r_held_git as _;
