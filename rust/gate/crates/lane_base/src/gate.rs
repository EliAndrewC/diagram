// Whether this process is the gate's own binary, read at run time (494 T35). WHY: a test build answered it by `cfg(test)`, which
// holds only in the crate under test: with the lane split into crates, a test of one calls another's plain library build, where
// `cfg(test)` is false - and a start there took the test harness for the supervisor's program, and a dispatch would have started
// the real `claude` (468 T158).

use std::path::{Path, PathBuf};

// The binary's name, `rust/gate/Cargo.toml`'s `[[bin]]`.
const NAME: &str = "l7r-gate";

// This process's own `l7r-gate`; none in any other program, a test harness (`l7r_gate_<crate>-<hash>`) among them.
#[must_use]
pub fn exe() -> Option<PathBuf> {
    std::env::current_exe().ok().filter(|p| is_gate(p))
}

// Whether `exe` is the gate's binary: the name itself, or the name as the kernel gives it once a newer build took its place
// (`l7r-gate (deleted)`).
fn is_gate(exe: &Path) -> bool {
    exe.file_name()
        .and_then(|n| n.to_str())
        .is_some_and(|n| n.strip_suffix(" (deleted)").unwrap_or(n) == NAME)
}

#[cfg(test)]
mod tests;
