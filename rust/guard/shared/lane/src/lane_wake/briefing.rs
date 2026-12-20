// A REPAIR THE LANE'S RUNNER IS BRIEFING (497 T08): the path that filed a lane repair (a batch's fix-up, the correctness tier's
// repair) holds the repair's turn (the lane crate's `dispatch/run/one_path.rs`: `flock` on [`path`]) from before its brief to after
// its `owed` line, and marks it with [`MARK`] as the brief begins. The brief registers the tree it takes at once and then builds
// there, while the moved `owed` line is written only once the builder has started, so this mark alone tells that tree from a task
// builder's meanwhile. WHY: from 18:08Z on 2026-12-19 the status line read `7 / 6 builders active` for b9, held from 18:00:15Z for
// r646, its `owed` line written at 18:12:00Z. The run list's brief of a repair holds the same turn UNMARKED: its tree counts
// until its `run-dispatch` move is written ([`super::silent::repairs_sent`], 497 T40). A mark whose lock no one holds is a killed runner's and says nothing. Here, beside [`super::launched`], because the
// count's readers (the queue's `repairs::runner_owned`) reach no gate crate.
// GUARD_EDIT_OK: feature 497 T08 - adding an operation: the repairs whose brief the lane's runner has under way

use std::fs::File;
use std::path::{Path, PathBuf};

use l7r_base::tool::flock;

// The directory of the briefing locks, in the lane's agents' directory.
pub const DIR: &str = "briefing";
// What a turn's lock file holds while the path that filed the repair briefs it.
pub const MARK: &str = "briefing";
// A turn's lock file is named by its repair between these two.
const NAMED: (&str, &str) = ("repair-", ".lock");

// The directory of the briefing locks under the git common directory `common`.
fn dir(common: &Path) -> PathBuf {
    super::launched::path(common).with_file_name(DIR)
}

// The lock file of repair `repair`'s turn under the git common directory `common`.
#[must_use]
pub fn path(common: &Path, repair: &str) -> PathBuf {
    dir(common).join(format!("{}{repair}{}", NAMED.0, NAMED.1))
}

// The repairs under `common` whose brief is under way: each turn's lock file that holds [`MARK`] and whose lock is held. The lock
// is asked shared, so two readers never take each other for its holder, and only of a marked file: the rest cost a look at their
// size.
#[must_use]
pub fn under_way(common: &Path) -> Vec<String> {
    let mut out: Vec<String> = std::fs::read_dir(dir(common))
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| {
            let name = e.file_name().to_string_lossy().into_owned();
            let repair = name.strip_prefix(NAMED.0)?.strip_suffix(NAMED.1)?;
            let marked = e.metadata().is_ok_and(|m| m.len() > 0);
            (marked && held(&e.path())).then(|| repair.to_owned())
        })
        .collect();
    out.sort();
    out
}

// GUARD_EDIT_OK: feature 497 T16 - widening an operation, the lock's reading asked by the lane's runner's refusals too
// Whether another holds the lock file at `path`.
#[must_use]
pub fn held(path: &Path) -> bool {
    File::open(path).is_ok_and(|f| {
        let free = flock(&f, "-sn");
        // let go by `flock -u`, not the close: a child another thread forks holds a copy of the descriptor (461 T14)
        let _ = free && flock(&f, "-u");
        !free
    })
}

#[cfg(test)]
mod tests;
