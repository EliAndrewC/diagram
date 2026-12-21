// The walk of what a shell command does to the tree (499 T97, out of `l7r_records` by its module graph): where a command's writes land,
// judged through its own `cd`s, variables and subshells, and the
// parked stages a command resumes, which the walk alone reads.

pub mod parked;
pub mod tree;
