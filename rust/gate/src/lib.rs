// The gate's own tools (feature 449 phase 2): one binary the Makefile's gate recipes call, each subcommand ported from the Python piece it replaces (T062-T069).
// ONE PROGRAM PER AREA BESIDE IT (499 T38, step 2 of the split 499 T31 measured): each area's verbs are a program of its own
// (`rust/gate/programs/<area>`, `l7r-gate-<area>`), to which `scripts/gates/l7r-gate.sh` hands a verb, so an edit of one area's crate
// rebuilds that area's program alone. `l7r-gate` stays the program over every crate: it answers every verb through the programs'
// own dispatch, the task and land verbs with the lane in process; the lane's runner, the guards that watch it and the shared build of
// develop know it by this name.

use std::path::PathBuf;

pub use l7r_gate_core::Reply;

// The program's name, its `[[bin]]`.
pub const NAME: &str = "l7r-gate";

// The working directory, where the landing and a task verb start.
fn here() -> PathBuf {
    std::env::current_dir().unwrap_or_default()
}

// The command line as the process was given it (feature 449 T143; `l7r_gate_program::cli_os`).
#[must_use]
pub fn cli_os(args: &[std::ffi::OsString]) -> Reply {
    l7r_gate_program::cli_os(NAME, args, &dispatch)
}

// The command line, every area's verbs answered here.
#[must_use]
pub fn cli(args: &[String]) -> Reply {
    l7r_gate_program::cli(NAME, args, &dispatch)
}

// The command line `args`: each area program's verbs by its own dispatch, the task and land verbs with the lane in process (499 T37),
// the lane's own by its program's, and `--version`.
fn dispatch(args: &[String]) -> Option<Reply> {
    let lane = l7r_gate_program_lane::InProcess {
        exe: l7r_gate_program_lane::exe(),
    };
    l7r_gate_program_rest::dispatch(args)
        .or_else(|| l7r_gate_program_checks::dispatch(args))
        .or_else(|| l7r_gate_program_measure::dispatch(args))
        .or_else(|| l7r_gate_program_reviews::dispatch(args))
        .or_else(|| l7r_gate_program_task::dispatch_with(args, &lane, &here()))
        // a hand-in that succeeded starts the lane's runner where the lane serves hand-ins (feature 461 T12, plan D2; T130, plan D17)
        .or_else(|| l7r_gate_program_land::dispatch_with(args, &lane, &here()))
        .or_else(|| l7r_gate_program_lane::dispatch(args))
        .or_else(|| version(args))
}

// `--version`: this binary's name and version.
fn version(args: &[String]) -> Option<Reply> {
    (args.first()? == "--version").then(|| Reply {
        stdout: format!("l7r-gate {}\n", env!("CARGO_PKG_VERSION")),
        stderr: String::new(),
        code: 0,
    })
}

#[cfg(test)]
mod tests;
