// A RUNNING PAGE-SESSION QUEUE'S MARK (477 T154): the page-session runner (`pages`' `runner/work.rs`) writes `page-queue.running`
// in its tree's own git directory as its queue starts - one line, its pid and its run log - and takes it down as it ends,
// finished or raised; `l7r-gate land --file-pages` (`land`'s `file_staged/pages.rs`, `make file-pages`) refuses a hand filing of
// the tree while the mark names a running queue, and lets through the queue's own filing at its end, which the runner tells by
// [`END_VAR`]. A mark names a running queue only where its pid is a live process whose argv holds its run log (the runner is
// `page-session --work ... <run log>`): a runner killed outright leaves its mark, and that pid gone, or reused by another
// process, holds nothing.
//
// WHY: the runner kept no lock or pid - a run log with `ALL DONE` last was the only sign a queue had ended - so `make
// file-pages` (477 T147) run by hand under a running session could move its checkout.

use std::path::{Path, PathBuf};

// The mark's file name, in the tree's own git directory ([`l7r_base::layout::own_git_dir`]).
pub const MARKER: &str = "page-queue.running";

// The variable the runner's own filing at its queue's end carries: its pid, which lets that filing through its own mark.
pub const END_VAR: &str = "L7R_PAGE_QUEUE_END";

// The mark of the tree whose top is `tree`.
#[must_use]
pub fn marker(tree: &Path) -> PathBuf {
    l7r_base::layout::own_git_dir(tree).join(MARKER)
}

// A running queue, as its mark names it.
#[derive(Debug, PartialEq, Eq)]
pub struct Running {
    pub pid: u32,
    pub run_log: String,
}

// The queue running in `tree`, where its mark names a process of `proc` (`/proc`) whose argv holds its run log; none otherwise.
#[must_use]
pub fn running(tree: &Path, proc: &Path) -> Option<Running> {
    let text = std::fs::read_to_string(marker(tree)).ok()?;
    let (pid, run_log) = text.trim_end_matches('\n').split_once(' ')?;
    let pid: u32 = pid.parse().ok()?;
    let argv = std::fs::read(proc.join(pid.to_string()).join("cmdline")).ok()?;
    argv.split(|b| *b == 0)
        .any(|a| a == run_log.as_bytes())
        .then(|| Running {
            pid,
            run_log: run_log.to_owned(),
        })
}

// The mark, held while this lives: taken down when it drops.
#[derive(Debug)]
pub struct Held(PathBuf);

impl Drop for Held {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}

// The queue of process `pid`, its run log `run_log`, marked running in `tree`.
//
// # Errors
//
// The mark cannot be written.
pub fn hold(tree: &Path, pid: u32, run_log: &str) -> Result<Held, String> {
    mark(tree, pid, run_log).map(Held)
}

// [`hold`]'s mark alone, left standing, and where it is: the launch writes it for the queue it started (501 T97), whose own `hold`
// finds it as it would write it and leaves it, so no reader meets it half written.
//
// # Errors
//
// The mark cannot be written.
pub fn mark(tree: &Path, pid: u32, run_log: &str) -> Result<PathBuf, String> {
    let at = marker(tree);
    let text = format!("{pid} {run_log}\n");
    if std::fs::read_to_string(&at).is_ok_and(|was| was == text) {
        return Ok(at);
    }
    std::fs::write(&at, text).map_err(|e| format!("{}: {e}", at.display()))?;
    Ok(at)
}

#[cfg(test)]
mod tests;
