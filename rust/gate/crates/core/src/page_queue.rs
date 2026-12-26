// PROCESS: PAGES_TREE_FILED_AT_QUEUE_END.running_queue_held
// A RUNNING PAGE-SESSION QUEUE'S MARK. A page-session queue files its tree's pages itself at its end, and a `make file-pages`
// run by hand under it could move the checkout it works in. So `page-queue.running` stands in the tree's own git directory
// while the queue runs - one line, its pid and its run log - and is taken down as the queue ends, finished or raised
// (`rust/gate/crates/pages/src/runner.rs` and `runner/work.rs`). `make file-pages`
// (`rust/gate/crates/land_filing/src/file_staged/pages.rs`) refuses a hand filing of the tree while the mark names a running
// queue, and lets through the queue's own filing at its end, which the runner tells by [`END_VAR`].
//
// A mark names a running queue only where its pid is a live process whose argv holds its run log (the runner is `page-session
// --work ... <run log>`): a runner killed outright leaves its mark, and that pid gone, or reused by another process, holds
// nothing.

use std::path::{Path, PathBuf};

// The mark's file name, in the tree's own git directory ([`l7r_text::layout::own_git_dir`]).
pub const MARKER: &str = "page-queue.running";

// The variable the runner's own filing at its queue's end carries: its pid, which lets that filing through its own mark.
pub const END_VAR: &str = "L7R_PAGE_QUEUE_END";

// The mark of the tree whose top is `tree`.
#[must_use]
pub fn marker(tree: &Path) -> PathBuf {
    l7r_text::layout::own_git_dir(tree).join(MARKER)
}

// A running queue, as its mark names it.
#[derive(Debug, PartialEq, Eq)]
pub struct Running {
    pub pid: u32,
    pub run_log: String,
}

// PROCESS: PAGES_TREE_FILED_AT_QUEUE_END.running_queue_held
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

// Whether a session works in `tree`: a queue marked running there ([`running`]), or a `claude` process of `proc` standing in it, which a
// session started past `make page-session` is.
#[must_use]
pub fn occupied(tree: &Path, proc: &Path) -> bool {
    let stands = |e: std::fs::DirEntry| {
        let comm = std::fs::read_to_string(e.path().join("comm")).unwrap_or_default();
        comm.trim_end() == "claude"
            && std::fs::read_link(e.path().join("cwd")).is_ok_and(|c| c.starts_with(tree))
    };
    let mut there = std::fs::read_dir(proc).into_iter().flatten().flatten();
    running(tree, proc).is_some() || there.any(stands)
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

// [`hold`]'s mark alone, left standing, and where it is: the launch writes it for the queue it started, whose own `hold` finds
// it as it would write it and leaves it, so no reader meets it half written.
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

// The request file, beside the mark: a run log and why its queue is to stop.
fn request(tree: &Path) -> PathBuf {
    marker(tree).with_file_name("page-queue.stop")
}

// The queue of `run_log` in `tree` asked to stop, `why` its reason. It names the run log, so one left behind stops no later queue.
//
// # Errors
//
// The request cannot be written.
pub fn ask_stop(tree: &Path, run_log: &str, why: &str) -> Result<(), String> {
    let at = request(tree);
    std::fs::write(&at, format!("{run_log}\n{why}\n")).map_err(|e| format!("{}: {e}", at.display()))
}

// Why the queue of `run_log` in `tree` was asked to stop; none where it was not.
#[must_use]
pub fn stop_asked(tree: &Path, run_log: &str) -> Option<String> {
    let text = std::fs::read_to_string(request(tree)).ok()?;
    let (of, why) = text.split_once('\n')?;
    (of == run_log).then(|| why.trim_end().to_owned())
}

#[cfg(test)]
mod tests;
