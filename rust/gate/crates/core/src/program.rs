// THE GATE PROGRAM THAT ANSWERS ANOTHER AREA'S VERB (502 T64). WHY: 499 T38 split `l7r-gate` into one program an area
// (`l7r-gate-task`, `l7r-gate-land`, ...), and code that ran its own executable (`std::env::current_exe`) with a verb of another area
// was then answered `no subcommand land`: 14 documentation launches were refused on 2026-12-22, a kept commit could not be applied
// (502 T44's start), and the memory sampler was not started again. So a call that runs the gate names the area whose verb it asks.
// A program that runs ITSELF again with a verb of its own (the sampler's worker, the page queue, the lane's runner) needs none of this.

use std::path::{Path, PathBuf};

// The area of `land`, `tick` and `backup-push`; `rust/gate/src/tests.rs` holds each name here to its program and the verbs asked of it.
pub const LAND: &str = "land";
// The area of `measure`.
pub const MEASURE: &str = "measure";

// The program that answers `area`'s verbs, for this process running as `exe`: `exe` where it is `l7r-gate`, which answers every verb,
// or `area`'s own program; the launcher of the tree it was started from (`L7R_GATE_TREE`, which the launcher sets on every exec; the
// working directory where unset) where it is another area's, or a gate whose file a newer build replaced. Any other program (a test's
// harness or stand-in) is itself.
#[must_use]
pub fn answering(exe: &Path, area: &str) -> PathBuf {
    let here = || std::env::current_dir().unwrap_or_default();
    let tree = std::env::var_os(crate::build::TREE).map_or_else(here, PathBuf::from);
    answering_in(exe, area, &tree)
}

// [`answering`], the launcher that of `tree`: a caller that holds its environment as a value reads the tree from it.
#[must_use]
pub fn answering_in(exe: &Path, area: &str, tree: &Path) -> PathBuf {
    if is_gate(exe) && !answers(exe, area) {
        return tree.join("scripts/gates/l7r-gate.sh");
    }
    exe.to_path_buf()
}

// Whether `exe` is `l7r-gate` or an area's program of it, its name as the kernel gives it (`l7r-gate-task (deleted)` once a newer build
// took its place). A test harness's name holds underscores (`l7r_gate_core-<hash>`), so it is none.
#[must_use]
pub fn is_gate(exe: &Path) -> bool {
    let name = name(exe);
    let name = name.strip_suffix(" (deleted)").unwrap_or(&name);
    name == "l7r-gate" || name.starts_with("l7r-gate-")
}

fn answers(exe: &Path, area: &str) -> bool {
    let name = name(exe);
    name == "l7r-gate" || name.strip_prefix("l7r-gate-") == Some(area)
}

fn name(exe: &Path) -> String {
    exe.file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .into_owned()
}

#[cfg(test)]
mod tests;
