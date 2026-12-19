// The correctness tier's runner's lock, stop request and command line (494 T35, moved down from `lane_runner/src/runner/check.rs`).

use std::path::{Path, PathBuf};

use crate::log;
use crate::tier::TIER;

// The tier's runner's lock, in the lane's directory.
pub const LOCK: &str = "check.lock";

// The stop request `make lane-stop` leaves for the tier's runner, in the lane's directory.
pub const STOP: &str = "check-stop-request";

// The tier's lock under the git common directory `common`.
#[must_use]
pub fn lock_path(common: &Path) -> PathBuf {
    common.join(log::DIR).join(LOCK)
}

// The tier's stop request under `common`.
#[must_use]
pub fn stop_path(common: &Path) -> PathBuf {
    common.join(log::DIR).join(STOP)
}

// The tier's live runner's pid.
#[must_use]
pub fn holder(common: &Path) -> Option<u32> {
    crate::locks::holder_at(&lock_path(common))
}

// The tier's runner's command line: the lane's with `--tier check` after `--work`.
#[must_use]
pub fn argv(exe: &Path, common: &Path) -> Vec<String> {
    vec![
        exe.to_string_lossy().into_owned(),
        "lane".to_owned(),
        "--work".to_owned(),
        "--tier".to_owned(),
        TIER.to_owned(),
        common.to_string_lossy().into_owned(),
    ]
}

#[cfg(test)]
mod tests;
