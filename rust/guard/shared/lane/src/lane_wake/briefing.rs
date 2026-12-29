// A repair the lane's runner is briefing: the path that filed a lane repair (a batch's fix-up, the correctness tier's repair) holds
// the repair's turn (the `lane_dispatch` crate's `dispatch/run/one_path.rs`: `flock` on [`path`]) from before its brief to after
// its `owed` line, and marks it with [`MARK`] as the brief begins. The brief registers the tree it takes at once and then builds
// there, while the moved `owed` line is written only once the builder has started; meanwhile this mark alone tells that tree from a
// task builder's, and without it the status line counts one builder too many. The run list's brief of a repair holds the same turn
// unmarked: its tree counts until its `run-dispatch` move is written ([`super::silent::repairs_sent`]). A mark whose lock no one
// holds is a killed runner's and says nothing. It is here, beside [`karo_lane_facts::launched`], because the count's readers (the queue's
// `repairs::runner_owned`) reach no gate crate.
//
// A BRIEF CUT OFF ([`cut_off`]): the runner that made it is gone and its lock with it, but what it wrote in the lock stands: a repair's
// mark, or in a task's lock its pid and command (the `task_base` crate's `run_held.rs`). So its tree waits for no builder's start.

use std::fs::File;
use std::path::{Path, PathBuf};

use karo_os::tool::flock;

// The directory of the briefing locks, in the lane's agents' directory.
pub const DIR: &str = "briefing";
// What a turn's lock file holds while the path that filed the repair briefs it.
pub const MARK: &str = "briefing";
// What the lane's runner writes in a task's lock it takes to brief the task, beside its pid.
pub const BRIEFS: &str = "the lane's runner's brief of it";
// A turn's lock file is named by its repair between these two.
const NAMED: (&str, &str) = ("repair-", ".lock");

// The directory of the briefing locks under the git common directory `common`.
fn dir(common: &Path) -> PathBuf {
    karo_lane_facts::launched::path(common).with_file_name(DIR)
}

// The lock file of repair `repair`'s turn under the git common directory `common`.
#[must_use]
pub fn path(common: &Path, repair: &str) -> PathBuf {
    dir(common).join(format!("{}{repair}{}", NAMED.0, NAMED.1))
}

// The briefing lock of task `task` of feature `key` under the git common directory `common`.
#[must_use]
pub fn task_path(common: &Path, key: &str, task: &str) -> PathBuf {
    dir(common).join(format!("{key}-{task}.lock"))
}

// The pid and the command written in the task's lock file at `path`: 0 where no pid is read, `another command` where none is named.
#[must_use]
pub fn stamp(path: &Path) -> (u64, String) {
    let text = std::fs::read_to_string(path).unwrap_or_default();
    let (pid, command) = text
        .split_once(' ')
        .unwrap_or((text.trim(), "another command"));
    (pid.parse().unwrap_or(0), command.to_owned())
}

// Whether the runner that last took the lock of one of `tasks` of feature `key` to brief it is gone (`proc` is `/proc`).
#[must_use]
pub fn cut_off(common: &Path, proc: &Path, key: &str, tasks: &[String]) -> bool {
    tasks.iter().any(|t| {
        let (pid, command) = stamp(&task_path(common, key, t));
        pid > 0 && command == BRIEFS && !proc.join(pid.to_string()).exists()
    })
}

// [`cut_off`] for the path that filed repair `repair`, whose turn's mark a brief that went on to its end clears.
#[must_use]
pub fn turn_cut_off(common: &Path, repair: &str) -> bool {
    let turn = path(common, repair);
    std::fs::read_to_string(&turn).is_ok_and(|t| t == MARK) && !held(&turn)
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

// Whether another holds the lock file at `path`.
#[must_use]
pub fn held(path: &Path) -> bool {
    File::open(path).is_ok_and(|f| {
        let free = flock(&f, "-sn");
        // let go by `flock -u`, not the close: a child another thread forks holds a copy of the descriptor
        let _ = free && flock(&f, "-u");
        !free
    })
}

#[cfg(test)]
mod tests;
