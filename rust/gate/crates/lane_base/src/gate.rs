// Whether this process is the gate's own binary, read at run time. `cfg(test)` cannot tell it: that holds only in the crate under
// test, and a test of one lane crate calls the plain library build of another. A start or a dispatch reached that way would take
// the test harness for the gate's program, or start the real `claude`.

use std::path::{Path, PathBuf};

// The binaries' names: the gate's own (`rust/gate/Cargo.toml`) and the lane's program (`rust/gate/programs/lane/Cargo.toml`),
// which a tree's launcher runs for the lane's verbs.
const NAMES: [&str; 2] = ["karo-gate", "karo-gate-lane"];

// This process's own binary where it is the gate's; none in any other program, a test harness (`karo_gate_<crate>-<hash>`) among
// them.
#[must_use]
pub fn exe() -> Option<PathBuf> {
    std::env::current_exe().ok().filter(|p| is_gate(p))
}

// Whether `exe` is the gate's binary: a name of [`NAMES`], or that name as the kernel gives it once a newer build has taken its
// place (`karo-gate (deleted)`).
fn is_gate(exe: &Path) -> bool {
    exe.file_name()
        .and_then(|n| n.to_str())
        .is_some_and(|n| NAMES.contains(&n.strip_suffix(" (deleted)").unwrap_or(n)))
}

#[cfg(test)]
mod tests;
