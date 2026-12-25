// What a reader below the lane asks of its runner: whether one lives, by the lock it holds, and which `stop` lines of its log hold a
// change and not the batch.

use std::path::Path;

use l7r_base::names::lane_dir;
use l7r_base::tool::flock;

// The runner's lock, in the lane's directory (the `lane_base` crate's `locks::LOCK`): held by `flock` while a runner lives.
pub const RUNNER_LOCK: &str = "lane.lock";

// Whether a runner holds the lane's lock: the file opened (never made) and the lock asked for at once, let go at once.
#[must_use]
pub fn runner_lives(common: &Path) -> bool {
    lock_held(common, RUNNER_LOCK)
}

// Whether a process holds the lock file `name` of the lane's directory (the lane's [`RUNNER_LOCK`], the correctness tier's
// `lane_wake::CHECK_LOCK`).
#[must_use]
pub fn lock_held(common: &Path, name: &str) -> bool {
    std::fs::File::open(lane_dir(common).join(name)).is_ok_and(|f| {
        let free = flock(&f, "-n");
        // let go by `flock -u`, not the close: a child another thread forks holds a copy of the descriptor
        let _ = free && flock(&f, "-u");
        !free
    })
}

// The `stop` line's field, `true`, that marks a stop which holds a change and not its batch: a change of a snapshot batch that the round
// arbiter holds (`lane_snapshot::run::snapshot::red`) leaves the batch, and the rest runs again. Such a stop reads
// `l7r_lane::lane_log::BatchState::Gating`, never `Stopped`.
pub const OPEN_FIELD: &str = "open";

#[cfg(test)]
mod tests;
