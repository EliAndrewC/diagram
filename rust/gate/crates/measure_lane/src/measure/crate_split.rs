// `l7r-gate measure crate-split` (`make crate-split-build`, `make crate-split-replay`; 497 T26): WHAT SPLITTING A CRATE BUYS, its
// compile memory and time and the code a commit compiles, measured the one way 494 T16, T40 and T41 each measured it by hand. Their
// scripts (`wrap.sh`, `run.sh`, `drive.sh`, `replay.py`; the last copy beside
// `docs/records/measurements/2026-12-19/494-t41-after-split/results.md`) were copied from task to task; this command stands in their
// place.
//
// - `build` (`build.rs`): a copy of the tree at one commit, built pass by pass - a warm pass, two clean passes of the named crates and
//   two passes after one body edit of each file named - each workspace rustc's peak memory and wall seconds logged by GNU time as
//   cargo's workspace wrapper (494 T16's `wrap.sh`), each pass's wall and load beside them. A pass done is not run again, so a run
//   cut off goes on from its first pass not done.
// - `report` (`build.rs`): the passes' peaks, a crate and kind a row, a pass a column, and the passes' walls.
// - `replay` (`replay.rs`): each commit since a date that touched a source file of the old crate, replayed on the crates it was split
//   into - the crates that now hold its files and every crate built on them - their lines against the old crate's whole.

pub mod build;
pub mod replay;

use super::reply;
use crate::Reply;

const USAGE: &str = "usage: l7r-gate measure crate-split build --work <dir> --repo <git dir> --rev <commit> --crates <package>... [--edit <label>=<path>]... [--workspace rust] [--toolchain <name>] [--cargo cargo] [--warm-jobs 3] [--root <live tree>]\n       l7r-gate measure crate-split report --work <dir>\n       l7r-gate measure crate-split replay --repo <git dir> --rev <commit> [--layout <commit>] --since <date> --old <source dir> --crates <crate dir>...\n";

// The usage, with why it was refused, exit 2.
fn usage(why: &str) -> Reply {
    reply(
        String::new(),
        format!("{USAGE}l7r-gate measure crate-split: error: {why}\n"),
        2,
    )
}

// `l7r-gate measure crate-split build|report|replay ...`.
#[must_use]
pub fn cli(args: &[String]) -> Reply {
    let rest = args.get(1..).unwrap_or(&[]);
    let done = match args.first().map(String::as_str) {
        Some("build") => build::cli(rest),
        Some("report") => build::report_cli(rest),
        Some("replay") => replay::cli(rest),
        _ => return usage("build, report or replay"),
    };
    match done {
        Ok(text) => reply(text, String::new(), 0),
        Err(Refused::Usage(why)) => usage(&why),
        Err(Refused::Failed(why)) => reply(String::new(), format!("{why}\n"), 1),
    }
}

// Why a step ended without its figures: its command line (exit 2) or what it ran (exit 1).
#[derive(Debug)]
pub enum Refused {
    Usage(String),
    Failed(String),
}

// A command's standard output, or what it said when it failed.
fn output(cmd: &mut std::process::Command) -> Result<String, Refused> {
    let out = cmd
        .output()
        .map_err(|e| Refused::Failed(format!("{cmd:?}: {e}")))?;
    if out.status.success() {
        Ok(String::from_utf8_lossy(&out.stdout).into_owned())
    } else {
        Err(Refused::Failed(format!(
            "{cmd:?}: {}",
            String::from_utf8_lossy(&out.stderr).trim()
        )))
    }
}

#[cfg(test)]
mod tests;
