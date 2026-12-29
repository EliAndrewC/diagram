// The runner's launch record, read by every hand that hands out a tree: the lane's runner records each builder it launches into a
// pool tree, one JSON line a launch in [`FILE`] of the lane's agents' directory (the `lane_dispatch` crate's `dispatch/alone.rs`
// writes it under the pool's turn). Without it a hand brief can put a second builder into a tree where the runner's is still
// starting, and the two edit the same files. Its reader is here, beside [`crate::agent::lives`], because both the gate (the
// runner's own second launch, a hand `make builder-brief` in the `task_base` crate's `run_held.rs`) and the guard (the builder
// dispatch, `builder-brief-hooks`, among others) ask it, and the guard reaches no gate crate.

use std::path::{Path, PathBuf};

use serde_json::Value;

use crate::agent;
use karo_text::names::lane_dir;

// The runner's record of the builders it launched into pool trees, one JSON line a launch.
pub const FILE: &str = "launched.jsonl";
// The lane's directory of the agents the runner started (the `lane_dispatch` crate's `dispatch::DIR`).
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
