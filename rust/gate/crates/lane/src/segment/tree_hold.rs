// A hold of the lane's tree while no batch is open, which validation shows as `rebuilding tools since H:MM`. The lane's runner
// brings the tree to its base and builds its tools before it writes a `rebuild` or `batch` line, and the lane's start and the
// correctness tier build in that tree too. In that time the log says nothing, and the line would show hand-ins queued with no
// work on them.
//
// It is read from the text of the lock file and never by trying the lock. A holder names itself there as it takes the lock and
// clears the name as it lets go, so a name whose `pid` lives is a hold. A try from every tree's status line, every 15 s, could
// take the lock from under a runner's own try and put its step off by a poll. Nor does `/proc/locks` always show the lock: one
// waited for is taken by a `flock(1)` child that has then exited (`l7r_base::tool::flock`), and the kernel leaves out a lock whose
// owner's pid it cannot translate. A holder that is killed leaves its name behind, which stops counting once its pid is gone.

use std::os::unix::fs::MetadataExt as _;
use std::path::Path;
use std::time::{Duration, SystemTime};

use crate::tree_lock;

// A hold younger than this reads as none. The lane's runner takes the lock on every poll ([`crate::locks::POLL_S`]) before it
// knows whether there is a batch to form, and lets go at once where there is none; the correctness tier takes it as briefly to
// compare its tool. A hold as old as a whole poll is past such a step. GUESS knob: how long an idle step holds the lock was not
// measured, but a real rebuild runs for minutes, so the line says it at most one poll late.
const ORDINARY_HOLD: Duration = Duration::from_secs(5);

// The lock file's time, which is when its holder last named itself, as `@<seconds>`, a form `date -d` reads. None where the file
// is missing, names no `pid <n>`, names one that is not alive under `proc` (`/proc`), or is younger than [`ORDINARY_HOLD`] at
// `now`. After a clock set back it reads as young.
pub(super) fn since(common: &Path, proc: &Path, now: SystemTime) -> Option<String> {
    let file = tree_lock::path(common);
    let meta = std::fs::metadata(&file).ok()?;
    let age = meta
        .modified()
        .ok()
        .and_then(|at| now.duration_since(at).ok());
    if age.is_none_or(|age| age < ORDINARY_HOLD) {
        return None;
    }
    let pid = pid(common)?;
    proc.join(pid.to_string())
        .is_dir()
        .then(|| format!("@{}", meta.mtime()))
}

// The pid the lock file names as the tree's holder; none where it names none.
pub(super) fn pid(common: &Path) -> Option<u64> {
    pid_of(&tree_lock::holder(common))
}

// The `pid <n>` a holder's name carries, as every holder of the lane's tree writes it (`the lane's runner (pid 10431), ...`).
fn pid_of(who: &str) -> Option<u64> {
    let (_, rest) = who.split_once("pid ")?;
    let digits: String = rest.chars().take_while(char::is_ascii_digit).collect();
    digits.parse().ok()
}
