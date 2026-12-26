// PROCESS: CHECKS_RERUN_ONLY_WHAT_CHANGED.tree_readers_apart
// A CRATE TESTED ONLY FOR A FILE ITS TESTS READ IS NOT COMPILED FOR IT. Promotion (`--own`, `changed.rs`) picks a crate where a file of
// its own moved, and where only a file its tests declare they read did. Building the second kind compiles every crate below it that
// moved too: 27 to 31% of promotion's compiling in the two days to 2026-12-26
// (`specs/open/standalone-tasks/measurements/2026-12-26/standalone-s1934-tier-builds/results.md`). So its reading tests, or all of them where it names no
// `readers`, first run on the program its tests last passed whole on, where that stands (`kept/program.rs`).
//
// - Green: the crate is done, and nothing is compiled. No green of it is kept, since the program may be behind in a crate below; the
//   landing's gate builds and tests every crate.
// - Red: the program may only be old, so the red is said nowhere but in a `test-standing` phase line, which no reader charges to a
//   change. The crate is then built and tested like any other, and that run is its answer.
// - No program stands, or the build has nothing to compile, or the run is filtered or fresh: as any other crate.

use std::fmt::Write as _;
use std::path::PathBuf;

use super::kept::{declared_readers, joined, program, Kept};
use super::side::{beside, Job};
use super::{shown, World};

// `found` less the crates of `reading` whose tests passed on the programs that stand, and the line of each of those.
pub(super) fn passed(
    world: &World,
    found: Vec<PathBuf>,
    reading: &[PathBuf],
    inputs: Option<&Kept>,
) -> (Vec<PathBuf>, String) {
    let Some(kept) = inputs.filter(|_| world.only.is_empty() && !world.no_reuse) else {
        return (found, String::new());
    };
    let (stand, exes): (Vec<PathBuf>, Vec<Vec<String>>) = reading
        .iter()
        .filter_map(|m| Some((m.clone(), program::standing(world, m, kept)?)))
        .unzip();
    // only the crates a build would compile something for: the rest are asked at no cost, and their green is kept
    let owed = joined::owed(world, "test", &stand, kept);
    let jobs: Vec<Job> = stand
        .iter()
        .zip(exes)
        .filter(|(m, _)| owed.iter().any(|(o, ..)| *o == m.as_path()))
        .map(|(m, exes)| Job {
            manifest: m.clone(),
            exes,
            readers: declared_readers(m),
            standing: true,
        })
        .collect();
    let ((), ran) = beside(world, jobs.len(), |start| jobs.into_iter().for_each(start));
    let mut said = String::new();
    let found = found
        .into_iter()
        .filter(|m| {
            let green = ran.get(m).filter(|r| r.code == 0);
            if let Some(ran) = green {
                let _ = writeln!(
                    said,
                    "rust-checks: test on {}: only files its tests read moved - {} passed on the test program that stands, nothing compiled: {}",
                    shown(world, m),
                    if declared_readers(m).is_empty() { "all its tests" } else { "its readers" },
                    summary(&ran.stdout)
                );
            }
            green.is_none()
        })
        .collect();
    (found, said)
}

// The first program's closing line.
fn summary(stdout: &str) -> &str {
    let mut lines = stdout.lines();
    lines
        .find(|l| l.starts_with("test result:"))
        .unwrap_or("no result line")
}
