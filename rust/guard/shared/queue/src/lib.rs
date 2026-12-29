// The builders' queue and its policy, the handout of a pool tree, and the record of the picks a `SCHED_OK` passed over. It builds on
// the shared crates below it and the event log; the set-down's guard, the guard and the gate's crates build on it.

pub mod builder_queue;
pub mod handout;
// GUARD_EDIT_OK: feature 511 T23 - a new operation, the one form of the scheduling policy's escape
pub mod sched_escape;
pub mod sched_pass;

// the git in memory its tests ask through `karo_git_seam` (S2363)
#[cfg(test)]
use karo_held_git as _;

#[cfg(test)]
mod testkit;
