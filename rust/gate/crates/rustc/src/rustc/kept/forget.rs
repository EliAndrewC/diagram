// A FRESH RED DROPS THE CRATE'S KEPT TEST GREENS (501 T60). A fresh run (`L7R_RUST_FRESH`) asks no kept green, so one red over inputs
// a green was kept at left that green on file, and the next run that was not fresh stood on it again. Such a green rests on something
// no key holds: the host's own state, which a test read. So every green of the crate's tests goes, whichever check or form of the run
// kept it, and its next run runs. A red that is the code's own loses nothing but runs of older code.
//
// WHY: 2026-12-21, run_state's stall watchdog test read the host's `/proc` and was red on `develop`, while `test unchanged on
// rust/guard/run_state - its last green result stands` was said of a run 7 hours old at check-3488's probe.

use std::path::Path;

use super::super::phase;
use super::{kept_path, Kept, World};

// Every kept file a test run or a coverage run stands on: the crate's by its key, its binaries', and a filtered run's.
const GREENS: [&str; 8] = [
    "test",
    "test-counters",
    "cover",
    "binary",
    "whole-binary",
    "cover-binary",
    "part",
    "parted",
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
        .flat_map(|kept| GREENS.map(|check| kept_path(&kept.git_dir, check, manifest)))
        .flatten()
    {
        // one that was never kept is not there
        let _ = std::fs::remove_file(at);
    }
}
