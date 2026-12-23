// The gate's view of the tree: the green-gate stamps, the delta and the engine paths, the verification state, the coverage
// exemptions, the lock that keeps a tree to one `make done` at a time, the time ratchets, and which checks a change starts.

pub mod checks;
pub mod delta;
pub mod exempt;
pub mod lock;
pub mod stamp;
pub mod state;

// The time ratchets (`l7r-gate measure ratchet`, `docs/settings/ratchets.json`), beside the cost tools' shared helpers.
pub mod measure {
    pub use l7r_gate_core::measure::*;
    pub mod ratchet;
}

pub use l7r_gate_core::{codeid, Reply};

#[cfg(test)]
pub(crate) mod layout_world;

// The repository the command was started in, or `.` outside one.
#[must_use]
pub fn top() -> std::path::PathBuf {
    stamp::toplevel().unwrap_or(std::path::PathBuf::from("."))
}
