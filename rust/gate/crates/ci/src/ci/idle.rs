// Whether a gate run is the idle timer's: `karo-gate switches idle`. The gate answers it itself, and no program of a project's, since every
// project's gate asks it: with no answer, `make done` run by hand would be recorded as the timer's, which grants no push.

use std::path::Path;

use karo_text::layout;

use crate::Reply;

// The idle timer's entry in its command line.
const IDLE_TIMER_MARK: &str = "--idle-tests";

// The process table this needs, given by the caller so that a test, not the machine, decides which exit of the walk it reaches.
pub trait Table {
    fn parent(&self, pid: u32) -> Option<u32>;
    fn cmdline(&self, pid: u32) -> String;
}

pub struct LiveTable;

impl Table for LiveTable {
    fn parent(&self, pid: u32) -> Option<u32> {
        let status = std::fs::read_to_string(format!("/proc/{pid}/status")).ok()?;
        status
            .lines()
            .find_map(|l| l.strip_prefix("PPid:"))
            .and_then(|v| v.trim().parse().ok())
    }

    fn cmdline(&self, pid: u32) -> String {
        let raw = std::fs::read(format!("/proc/{pid}/cmdline")).unwrap_or_default();
        String::from_utf8_lossy(&raw).replace('\0', " ")
    }
}

fn ancestors(pid: u32, table: &dyn Table) -> Vec<u32> {
    let (mut out, mut at) = (Vec::new(), pid);
    while at > 1 && out.len() < 64 {
        match table.parent(at) {
            Some(parent) if parent > 0 => {
                out.push(parent);
                at = parent;
            }
            _ => break,
        }
    }
    out
}

// PROCESS: IDLE_SESSION_RUNS_TESTS.own_record
// Does this process descend from the idle timer that wrote `idle-tests.running` in the git common directory? The Makefile runs the
// gate as `idle-done` where it does, so that an unattended gate neither grants nor revokes a push.
pub fn idle_context(top: &Path, pid: u32, table: &dyn Table) -> bool {
    // the git common directory, where the timer writes it: a worktree's `.git` is a file
    let common = layout::common_dir(top).unwrap_or_else(|| top.join(".git"));
    let Some(timer) = std::fs::read_to_string(common.join("idle-tests.running"))
        .ok()
        .and_then(|t| t.trim().parse::<u32>().ok())
    else {
        return false;
    };
    let line = table.cmdline(timer);
    ancestors(pid, table).contains(&timer)
        && line.contains(IDLE_TIMER_MARK)
        && line.contains(" timer ")
}

// PROCESS: EVERYTHING_RUNS_THROUGH_MAKE.run_under_make
// `karo-gate switches idle`: 1 under the idle timer, else 0; refused outside this project's make.
pub fn guarded(root: &Path, procs: &dyn karo_gate_core::via_make::Procs) -> Reply {
    let tree = crate::codeid::gate_tree(root);
    let refused =
        karo_gate_core::via_make::refusal(procs, &tree, "l7r.diagram.switches", "switches");
    let under = u8::from(idle_context(root, std::process::id(), &LiveTable));
    match refused {
        Some(stderr) => Reply {
            stdout: String::new(),
            stderr,
            code: 2,
        },
        None => Reply {
            stdout: format!("{under}\n"),
            stderr: String::new(),
            code: 0,
        },
    }
}

#[cfg(test)]
mod tests;
