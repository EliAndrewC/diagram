// PROCESS: DISK_SWEPT_BY_AGE.git_cleaned_nightly
// Git's own cleanup (`git gc`), started once a night. Left to itself git starts one behind a commit, whenever enough loose objects stand,
// so on a busy day it ran again and again beside the builders. The setting `gc.auto` (`scripts/container/setup-dev-env.sh`) now stands
// above some days' objects, and a runner starts the cleanup here, beside its step, as it does the disk's sweep (`disk.rs`).
//
// The start is stamped before it is made, for both runners to read; of two started in one instant git's own lock (`gc.pid`) ends one. A
// night with no runner is passed over, and where many are, git starts its own at the setting.

use std::path::Path;
use std::process::{Command, Stdio};

use karo_text::names::lane_dir;

// The hours of the GM's clock a cleanup may start in.
// GUESS: the builders work at night too, and from 1 to 6 AM the container has 2 GiB more memory.
// PROCESS: DISK_SWEPT_BY_AGE.git_cleaned_nightly
pub const NIGHT: std::ops::Range<i64> = 3..6;
// The least seconds between two starts (12 hours), which makes it one a night.
// GUESS: any time longer than the night's hours and shorter than the day between them serves.
// PROCESS: DISK_SWEPT_BY_AGE.git_cleaned_nightly
pub const AGAIN_S: i64 = 43_200;

// The stamp in the lane's directory: its time is the last start's.
pub const STARTED: &str = "git-cleanup.started";

// Whether a cleanup is due at `now` (seconds since 1970), the last started at `last` (None: never).
#[must_use]
pub fn due(now: i64, last: Option<i64>) -> bool {
    let hour = (now.div_euclid(3600) + karo_os::iso::gm_utc_offset_hours()).rem_euclid(24);
    NIGHT.contains(&hour) && last.is_none_or(|l| now - l >= AGAIN_S)
}

// A runner's look: whether a cleanup was started. None is in a test harness, which is no runner.
pub fn sweep(common: &Path) -> bool {
    crate::gate::exe().is_some() && look(common, seconds(std::time::SystemTime::now()))
}

fn seconds(t: std::time::SystemTime) -> i64 {
    t.duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs().cast_signed())
}

// [`sweep`] at `now`.
fn look(common: &Path, now: i64) -> bool {
    let stamp = lane_dir(common).join(STARTED);
    let last = std::fs::metadata(&stamp).and_then(|m| m.modified()).ok();
    // an unstamped start would be made again at each look
    due(now, last.map(seconds))
        && std::fs::write(&stamp, "").is_ok()
        && Command::new("setsid")
            .args(["-f", "nice", "-n", "19", "ionice", "-c", "3", "git", "-C"])
            .arg(common)
            .args(["gc", "--quiet"])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .is_ok_and(|s| s.success())
}

#[cfg(test)]
mod tests;
