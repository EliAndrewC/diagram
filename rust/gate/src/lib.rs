// The gate's own tools: one program over every crate. Each area's verbs are also a program of their own (`rust/gate/programs/<area>`,
// `karo-gate-<area>`), to which `scripts/gates/karo-gate.sh` hands a verb, so an edit of one area's crate rebuilds that area's program
// alone. `karo-gate` answers every verb through the programs' own dispatch, the task and land verbs with the lane in process; the lane's
// runner, the guards that watch it and the shared build of develop know it by this name.
// PROCESS: CRATE_SPLIT_BY_ITS_USERS.program_per_area

use std::path::PathBuf;

pub use karo_gate_core::Reply;

// The program's name, its `[[bin]]`.
pub const NAME: &str = "karo-gate";

// The working directory, where the landing and a task verb start.
fn here() -> PathBuf {
    std::env::current_dir().unwrap_or_default()
}

// The command line as the process was given it, its words as bytes: only `log guard` takes one that is not UTF-8.
#[must_use]
pub fn cli_os(args: &[std::ffi::OsString]) -> Reply {
    karo_gate_program::cli_os(NAME, args, &dispatch)
}

// The command line, every area's verbs answered here.
#[must_use]
pub fn cli(args: &[String]) -> Reply {
    karo_gate_program::cli(NAME, args, &dispatch)
}

// The command line `args`: each area program's verbs by its own dispatch, the task and land verbs with the lane in process, the lane's
// own by its program's, and `--version`.
fn dispatch(args: &[String]) -> Option<Reply> {
    let lane = karo_gate_program_lane::InProcess {
        exe: karo_gate_program_lane::exe(),
    };
    karo_gate_program_rest::dispatch(args)
        .or_else(|| karo_gate_program_checks::dispatch(args))
        .or_else(|| karo_gate_program_measure::dispatch(args))
        .or_else(|| karo_gate_program_reviews::dispatch(args))
        .or_else(|| karo_gate_program_task::dispatch_with(args, &lane, &here()))
        // a hand-in that succeeded starts the lane's runner where the lane serves hand-ins
        .or_else(|| karo_gate_program_land::dispatch_with(args, &lane, &here()))
        .or_else(|| karo_gate_program_lane::dispatch(args))
        .or_else(|| version(args))
}

// `--version`: this binary's name and version.
fn version(args: &[String]) -> Option<Reply> {
    (args.first()? == "--version").then(|| Reply {
        stdout: format!("karo-gate {}\n", env!("CARGO_PKG_VERSION")),
        stderr: String::new(),
        code: 0,
    })
}

// the git in memory its tests ask through `karo_git_seam` (S2363)
#[cfg(test)]
use karo_held_git as _;

#[cfg(test)]
mod tests;
