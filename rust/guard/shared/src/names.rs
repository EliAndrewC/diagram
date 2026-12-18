// THE NAMES EVERY PIECE SHARES (494 T39): the logs', the queue's and the lane's file names, the refs and tags that modules under the
// builders' queue and the lane read too. They stood in `builder_queue` and `lane_wake`, so a module asking for one constant reached
// the whole queue, part of the import cycle of 27 modules 494 T16 measured
// (`docs/records/measurements/2026-12-18/494-t16-shared-guard-split/results.md`). This module names no other of the crate.
// GUARD_EDIT_OK: feature 494 T39 - constants moved to a lower module, no behavior changed

use std::path::{Path, PathBuf};

// The queue's file, in a feature's directory.
pub const QUEUE_FILE: &str = "queue.txt";
// The pool's log, in the git common directory, where `make builder-done` writes a `done` line.
pub const POOL_LOG: &str = "builder-pool.log";
// Where a done commit is kept until it is carried: `refs/l7r/done/<feature>-<task>`.
pub const DONE_REFS: &str = "refs/l7r/done/";
// The lane's directory, in the git common directory.
pub const LANE_DIR: &str = "l7r-lane";
// The lane's log, in [`LANE_DIR`].
pub const LANE_LOG: &str = "lane.jsonl";
// GUARD_EDIT_OK: feature 477 T649 - the measurement class's tag, read beside `[measure]` by the brief's measurement reading
// The measurement class's tag (477 T649), read with `[measure]` by `builder_brief::measurement`.
pub const MEASUREMENT_TAG: &str = "[measurement]";
// The tools' branch a hand-in lands on at `hand-in-base` `staged` (461 plan D17), promoted to `develop` by the correctness tier.
pub const STAGING: &str = "refs/heads/staging";

// The lane's directory under the git common directory `common`.
#[must_use]
pub fn lane_dir(common: &Path) -> PathBuf {
    common.join(LANE_DIR)
}
