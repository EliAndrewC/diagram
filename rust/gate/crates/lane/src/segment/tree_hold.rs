//! A HOLD OF THE LANE'S TREE WITH NO BATCH FORMED (470 T156): validation reads `rebuilding tools since H:MM` while any holder has the
//! lane's tree's lock (`tree_lock`) and no batch is open - the lane runner forming a batch (it brings the tree to its base and builds
//! its tools before its `rebuild` line and its `batch` line, `runner::run`'s `step` and `outrun`), the lane's start resetting and
//! building the tree, or the correctness tier's runner or start building or comparing the tree's tool. H:MM is the lock file's time,
//! written as its holder named itself. WHY: at ~01:30Z 2026-12-06 `make lane` said the tree was held by the lane's runner (pid 10431),
//! forming a batch, its build behind develop's and its restart on the new build owed, while the segment read a bare
//! `validation: 5 waiting` - the runner wrote its `rebuild` line only at 01:33:00Z, so 470 T134's reading of the log named nothing.
//!
//! READ FROM THE LOCK FILE'S TEXT, never a try of the lock: a holder names itself there as it takes the lock and clears it as it lets
//! go (`tree_lock::Held`'s drop), so a name standing whose `pid` lives (`/proc/<pid>`) is a hold. A try every 15 s from each tree's
//! status line would take the lock from under a runner's own try, putting its batch step off a poll; and `/proc/locks` does not show
//! it - `l7r_shared::tool::flock` takes it through a `flock(1)` child that has exited, and the kernel leaves out a lock whose owner's
//! pid it cannot translate (measured 2026-12-06: a lock so taken held, absent from `/proc/locks`). A holder killed before its drop
//! leaves its name, read as no hold once its pid is gone.

use std::os::unix::fs::MetadataExt as _;
use std::path::Path;

use crate::tree_lock;

/// The lock file's time as a log line's `utc` (`@<seconds>`, which `date -d` reads) where a holder named in it lives under `proc`
/// (`/proc`); none where the file is missing or blank, its name has no `pid <n>` or that pid is gone.
pub(super) fn since(common: &Path, proc: &Path) -> Option<String> {
    let file = tree_lock::path(common);
    let meta = std::fs::metadata(&file).ok()?;
    let who = tree_lock::holder(common);
    let pid = pid_of(&who)?;
    proc.join(pid.to_string())
        .is_dir()
        .then(|| format!("@{}", meta.mtime()))
}

/// The `pid <n>` a holder's name carries, as every holder of the lane's tree writes it (`the lane's runner (pid 10431), ...`).
fn pid_of(who: &str) -> Option<u32> {
    let (_, rest) = who.split_once("pid ")?;
    let digits: String = rest.chars().take_while(char::is_ascii_digit).collect();
    digits.parse().ok()
}
