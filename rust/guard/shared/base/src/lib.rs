// What the guards' hooks and the gate's crates read above `karo_text` and `karo_os`: the escape rule, make's targets, waits, a list's cap, a
// message said once, kept files, digests, diffs, settings and usage - the part that changes most, apart from the two below it, so
// an edit here recompiles neither them nor `karo_records` and `karo_tree_walk` (S164).

// the git in memory its tests ask through `karo_git_seam` (S2363)
#[cfg(test)]
use karo_held_git as _;

pub mod cited_url;
pub mod diff;
pub mod difflib;
pub mod escape;
pub mod harness;
pub use karo_os::held;
pub mod kept_file;
pub mod kept_tree;
pub mod light_builds;
pub mod listed;
pub mod make;
pub mod number_ranges;
pub mod once;
pub mod pids;
pub mod poll;
pub mod sha256;
pub mod soft_cap;
pub mod state;
pub mod transcript;
pub mod typed_cost;
pub mod untracked;
pub mod usage;
pub mod wait;

// The suites' tooling the gate's `registry` tests read: what a Python file imports and quotes.
pub mod suite_tools {
    pub mod pylex;
}
