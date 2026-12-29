// What a reader below the lane asks of its runner: whether one lives, by the lock it holds, and which `stop` lines of its log hold a
// change and not the batch.

use std::path::{Path, PathBuf};

use karo_os::tool::flock;
use karo_text::names::lane_dir;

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

// The live runner's pid that the lock file `path` (the lane's, or the correctness tier's) names: only where that process holds the
// lock itself ([`holds`]). The lock being held is not enough, because a runner takes the lock before it writes its pid (writing first
// could overwrite a live runner's), so for an instant the file still names the last runner. Read alone, it would have a stop signal
// that dead pid's group, or take another process that has the pid by now for the runner. In that instant this is `None`.
#[must_use]
pub fn holder_at(path: &Path) -> Option<u32> {
    std::fs::read_to_string(path)
        .ok()?
        .trim()
        .parse()
        .ok()
        .filter(|pid| holds(*pid, path))
}

// Whether process `pid` holds the `flock` on `lock`: one of its descriptors is that file (by device and inode) and the kernel's
// `/proc/<pid>/fdinfo/<fd>` lists a `FLOCK` lock on it - which the kernel shows only on the open file holding the lock, never on
// another open of the same file. A dead pid, a zombie (its descriptors closed) or a pid reused by another process holds none.
#[must_use]
pub fn holds(pid: u32, lock: &Path) -> bool {
    use std::os::unix::fs::MetadataExt as _;
    let proc = PathBuf::from(format!("/proc/{pid}"));
    std::fs::metadata(lock).is_ok_and(|want| {
        std::fs::read_dir(proc.join("fd"))
            .into_iter()
            .flatten()
            .flatten()
            .filter(|fd| {
                std::fs::metadata(fd.path())
                    .is_ok_and(|m| (m.dev(), m.ino()) == (want.dev(), want.ino()))
            })
            .any(|fd| {
                std::fs::read_to_string(proc.join("fdinfo").join(fd.file_name()))
                    .is_ok_and(|info| flocked(&info))
            })
    })
}

// A descriptor's `fdinfo` lists a `FLOCK` lock held on its open file.
fn flocked(info: &str) -> bool {
    info.lines()
        .any(|l| l.starts_with("lock:") && l.contains("FLOCK"))
}

// The `stop` line's field, `true`, that marks a stop which holds a change and not its batch: a change of a snapshot batch that the round
// arbiter holds (`lane_snapshot::run::snapshot::red`) leaves the batch, and the rest runs again. Such a stop reads
// `karo_lane::lane_log::BatchState::Gating`, never `Stopped`.
pub const OPEN_FIELD: &str = "open";

#[cfg(test)]
mod tests;
