// The gate's view of the tree: the green-gate stamps, the delta and the engine paths, the verification state,
// the lock that keeps a tree to one `make done` at a time, the time ratchets, and which checks a change starts.

pub mod checks;
pub mod delta;
pub mod lock;
pub mod scans;
pub mod stamp;
pub mod state;

// The time ratchets (`karo-gate measure ratchet`, `rust/gate/crates/tree/ratchets.json`), beside the cost tools' shared helpers.
pub mod measure {
    pub use karo_gate_core::measure::*;
    pub mod ratchet;
}

pub use karo_gate_core::{codeid, Reply};

// the git in memory its tests ask through `karo_git_seam` (S2363)
#[cfg(test)]
use karo_held_git as _;

#[cfg(test)]
pub(crate) mod layout_world;

// The repository the command was started in, or `.` outside one.
#[must_use]
pub fn top() -> std::path::PathBuf {
    stamp::toplevel().unwrap_or(std::path::PathBuf::from("."))
}
