// PROCESS: CHECKS_RERUN_ONLY_WHAT_CHANGED.fresh_red_drops_greens
// A FRESH RED DROPS THE CRATE'S KEPT TEST GREENS. A fresh run (`KARO_RUST_FRESH`) asks no kept green, so one that is red over inputs a
// green was kept at would leave that green on file for the next run that is not fresh to stand on. Such a green rests on something no
// key holds: the host's own state, which a test read. So every green of the crate's tests goes, whichever check or form of the run
// kept it, and its next run runs. A red that is the code's own loses nothing but runs of older code.

use std::path::Path;

use super::super::phase;
use super::{kept_path, Kept, World};

// Every kept file a test run or a coverage run stands on: the crate's by its key, its binaries', its programs that stand, and a filtered run's.
const GREENS: &[&str] = &[
    "test",
    "test-counters",
    "cover",
    "binary",
    "whole-binary",
    super::program::PROGRAM,
    "cover-binary",
    "part",
    "parted",
    super::reached::REACHED,
];

// After a red `cmd` of the crate of `manifest`: its kept test greens gone, where the run was a fresh one of its tests.
pub(in crate::rustc) fn after_red(
    world: &World,
    cmd: &str,
    manifest: &Path,
    inputs: Option<&Kept>,
) {
    let fresh_test = world.no_reuse && phase::step_of(cmd) == Some("test");
    for at in inputs
        .filter(|_| fresh_test)
        .into_iter()
        .flat_map(|kept| {
            GREENS
                .iter()
                .map(|check| kept_path(&kept.git_dir, check, manifest))
        })
        .flatten()
    {
        // one that was never kept is not there
        let _ = std::fs::remove_file(at);
    }
}
