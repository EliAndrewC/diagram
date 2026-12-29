// `karo-gate measure crate-split` (`make crate-split-build`, `make crate-split-replay`): what splitting a crate buys, in compile memory,
// compile time and the code a commit compiles, measured the same way for every split so that the figures of two can be compared.
//
// - `build` (`build.rs`): a copy of the tree at one commit, built pass by pass - a warm pass, two clean passes of the named crates and two
//   passes after a body edit of each file named. GNU time, run as cargo's workspace wrapper, logs each workspace rustc's peak memory and
//   wall seconds; each pass's wall and load are written beside them. A pass done is not run again, so a run cut off goes on from its first
//   pass not done.
// - `report` (`build.rs`): the passes' peaks, a crate and kind a row, a pass a column, and the passes' walls.
// - `replay` (`replay.rs`): each commit since a date that touched a source file of the old crate, replayed on the crates it was split into
//   - the crates that now hold its files and every crate built on them - their lines against the old crate's whole.

pub mod build;
pub mod replay;

use super::reply;
use crate::Reply;

const USAGE: &str = "usage: karo-gate measure crate-split build --work <dir> --repo <git dir> --rev <commit> --crates <package>... [--edit <label>=<path>]... [--workspace rust] [--toolchain <name>] [--cargo cargo] [--warm-jobs 3] [--root <live tree>]\n       karo-gate measure crate-split report --work <dir>\n       karo-gate measure crate-split replay --repo <git dir> --rev <commit> [--layout <commit>] --since <date> --old <source dir> --crates <crate dir>...\n";

// The usage, with why it was refused, exit 2.
fn usage(why: &str) -> Reply {
    reply(
        String::new(),
        format!("{USAGE}karo-gate measure crate-split: error: {why}\n"),
        2,
    )
}

// `karo-gate measure crate-split build|report|replay ...`.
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
    let out = karo_os::spawn::output(cmd).map_err(|e| Refused::Failed(format!("{cmd:?}: {e}")))?;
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
