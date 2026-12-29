// PROCESS: `POOL_TREES_KEPT_BUSY.run_list`
// THE LOCK OF THE POOL'S LISTS: a change of one reads its file whole and writes it whole, so of two at once the later write drops what the
// earlier one put in. Every such change of the hold's file, the priority's, the GM's marks', the categories', the detection tasks', the
// features' forms and the passes holds this one lock from its read to its write: one lock for all, since a priority stands in two of
// them. WHY: on 2026-12-28 two tasks put first by `make prioritize` were off the list half a minute later (S2452).
//
// A reader takes none: each file is swapped in by a rename. The slow part of a change, tasks looked up in git, is done before it is taken.

use std::cell::RefCell;
use std::path::{Path, PathBuf};

use karo_os::tool::{flock_within, Held};

// The lock's file, in the git common directory.
pub const FILE: &str = "pool-lists.lock";

// PROCESS: GUESS
// How long a change waits for another, in seconds, before it is refused. GUESS: a knob, far past one read and write of a small file.
const WAIT_S: f64 = 30.0;

thread_local! {
    // The common directories whose lock this thread holds: a change made within another takes no lock of its own.
    static HELD: RefCell<Vec<PathBuf>> = const { RefCell::new(Vec::new()) };
}

// The lock held, let go when this is dropped; empty within a change that holds it, and where no directory is.
#[must_use]
pub struct Lists(Option<(PathBuf, Held)>);

impl Drop for Lists {
    fn drop(&mut self) {
        if let Some((common, _)) = &self.0 {
            HELD.with_borrow_mut(|all| all.retain(|c| c != common));
        }
    }
}

// The lock of the lists under `common`, waited for.
//
// # Errors
// The lock's path, and that it was held past the wait or could not be taken.
pub fn taken(common: &Path) -> Result<Lists, String> {
    within(common, WAIT_S)
}

fn within(common: &Path, secs: f64) -> Result<Lists, String> {
    // where the directory is missing there is no list to lose, and the write says so itself; taking the lock would make it
    if !common.is_dir() || HELD.with_borrow(|all| all.iter().any(|c| c == common)) {
        return Ok(Lists(None));
    }
    let at = common.join(FILE);
    let lock = flock_within(&at, secs)
        .map_err(|e| format!("{}: {e}", at.display()))?
        .ok_or_else(|| format!("{}: held by another change past {secs} s", at.display()))?;
    HELD.with_borrow_mut(|all| all.push(common.to_owned()));
    Ok(Lists(Some((common.to_owned(), Held(lock)))))
}

#[cfg(test)]
mod tests;
