// THE RUNNER'S LAUNCH RECORD, READ BY EVERY HAND THAT HANDS OUT A TREE (feature 477 T611, from 477 T556): the lane's runner records
// each builder it launches into a pool tree, one JSON line a launch in [`FILE`] of the lane's agents' directory (the lane crate's
// `dispatch/alone.rs` writes it under the pool's turn). Its reader is here, beside [`super::agent::lives`], because the runner's
// own second launch (`alone.rs`), a hand `make builder-brief` (the task crate's `builder_brief/run_held.rs`) and the guard's
// builder dispatch (`builder-brief-hooks`) each ask it, and the guard reaches no gate crate. WHY: on 2026-12-16 at ~08:44Z the
// session's hand brief of 485 T126 printed a block for b2 while the runner's `claude -p` builder of it (pid 465037) was starting
// there, and the hand-dispatched builder found the other's edits appearing mid-run.
// GUARD_EDIT_OK: feature 477 T611 - adding an operation: the runner's launch record read by builder-brief and the dispatch guard

use std::path::{Path, PathBuf};

use serde_json::Value;

use super::agent;
use l7r_base::names::lane_dir;

// The runner's record of the builders it launched into pool trees, one JSON line a launch.
pub const FILE: &str = "launched.jsonl";
// The lane's directory of the agents the runner started (the lane crate's `dispatch::DIR`).
pub const AGENTS: &str = "agents";

// The record's path under the git common directory `common`.
#[must_use]
pub fn path(common: &Path) -> PathBuf {
    lane_dir(common).join(AGENTS).join(FILE)
}

// One launch as recorded.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Launch {
    pub pid: u64,
    pub marker: String,
    pub utc: String,
    pub agent_log: String,
}

// The last launch the record at `file` holds into `tree` whose builder still lives under `proc` ([`agent::lives`]: its pid, its
// marker in its environment); none where none does.
#[must_use]
pub fn working(file: &Path, proc: &Path, tree: &Path) -> Option<Launch> {
    let text = std::fs::read_to_string(file).unwrap_or_default();
    let here = tree.to_string_lossy();
    let s = |v: &Value| v.as_str().unwrap_or_default().to_owned();
    let lines: Vec<Value> = text
        .lines()
        .filter_map(|l| serde_json::from_str(l).ok())
        .collect();
    lines
        .iter()
        .rev()
        .filter(|l| l["tree"] == here.as_ref())
        .map(|l| Launch {
            pid: l["pid"].as_u64().unwrap_or(0),
            marker: s(&l["marker"]),
            utc: s(&l["utc"]),
            agent_log: s(&l["agent_log"]),
        })
        .find(|l| agent::lives(proc, l.pid, &l.marker))
}

#[cfg(test)]
mod tests;
