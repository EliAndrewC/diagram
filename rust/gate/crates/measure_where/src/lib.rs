// Where a feature's time went, and what every report of time reads: the event lines and their fast reader, `make where-time`, `make
// feature-report` with its phases and regressions, and the names the task times share with the reports beside them (`shared`). The task
// times, the usage log and the sampler are crates of their own above this one, so an edit of theirs is not one of its users'.

pub mod measure;

#[cfg(test)]
use karo_gate_core::ci::layout_world;
use karo_gate_core::Reply;
#[cfg(test)]
use karo_gate_tree::checks;

// the git in memory its tests ask through `karo_git_seam` (S2363)
#[cfg(test)]
use karo_held_git as _;
