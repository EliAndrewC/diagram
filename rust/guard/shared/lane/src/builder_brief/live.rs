// THE SESSION'S LIVE BUILDERS (477 T489): each agent of a session whose prompt holds a brief's marker and whose own transcript
// moved within a bound - read from the session's `subagents` directory itself, never from what the session's transcript reads as
// running or which tasks read as in progress. WHY: at ~14:25Z on 2026-12-13 `make builder-status` said "No builder of an open task
// reads as running" while the session's r497 builder (477 T440, b4, `a10d640d6a839a86a`) wrote its transcript until 14:48Z - the
// probe named only builders of a task it read as in progress, and T440 was ticked onto develop - so the session briefed a second
// builder into b4 at 14:26:53Z (`aff2dc5c473173f2f`). `make builder-status` names these, and `make builder-brief` refuses a hand
// brief into a tree one of them holds.
// GUARD_EDIT_OK: 477 T489 - a new operation, the session's live builders, read by builder-status and builder-brief

use std::fs::File;
use std::io::{BufRead as _, BufReader};
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use serde_json::Value;

use super::{parse, Marker};

// How long a builder's transcript may be silent and its builder still read as alive, in seconds: the idle check's stall bound
// (`set_down_hooks::stalls::STALL_SECS`, a GUESS of 600, about twice the longest silence of an agent at work measured 2026-11-23).
// PROCESS: GUESS
pub const LIVE_SECS: u64 = 600;

// A builder read as alive.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Live {
    // Its agent id (`agent-<id>.jsonl`).
    pub id: String,
    // Its brief's marker: its feature, task and tree.
    pub marker: Marker,
    // How long ago its transcript last moved.
    pub silent: Duration,
}

impl Live {
    // Its line in a report: id, feature and task, tree and its transcript's last move.
    #[must_use]
    pub fn line(&self) -> String {
        format!(
            "- {} {} {}: live in {}, its transcript moved {} s ago",
            self.id,
            self.marker.feature,
            self.marker.task,
            self.marker.tree.display(),
            self.silent.as_secs()
        )
    }
}

// An agent's own transcript's first record: its prompt and the time it started; null where the file or the line cannot be read.
#[must_use]
pub fn first(transcript: &Path) -> Value {
    let Ok(file) = File::open(transcript) else {
        return Value::Null;
    };
    // A line that cannot be read leaves `first` unparsable (empty, or a valid prefix cut short), so it reads as null below.
    let mut first = String::new();
    let _ = BufReader::new(file).read_line(&mut first);
    serde_json::from_str(&first).unwrap_or(Value::Null)
}

// An agent's prompt: its own transcript's first record's text (a string, or its first text block), "" where it has none.
#[must_use]
pub fn prompt(transcript: &Path) -> String {
    let record = first(transcript);
    let content = &record["message"]["content"];
    content
        .as_str()
        .or_else(|| {
            content
                .as_array()
                .and_then(|blocks| blocks.iter().find_map(|b| b["text"].as_str()))
        })
        .unwrap_or_default()
        .to_owned()
}

// Every agent in the session's `subagents` directory `dir` whose prompt holds a brief's marker and whose own transcript moved
// within `bound` before `now`, in id order; none where the directory cannot be read. Only a recent transcript's first line is read.
#[must_use]
pub fn live(dir: &Path, bound: Duration, now: SystemTime) -> Vec<Live> {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut found: Vec<Live> = entries
        .filter_map(Result::ok)
        .filter_map(|e| {
            let name = e.file_name().to_string_lossy().into_owned();
            let id = name
                .strip_prefix("agent-")?
                .strip_suffix(".jsonl")?
                .to_owned();
            let at = e.metadata().and_then(|m| m.modified()).ok()?;
            let silent = now.duration_since(at).unwrap_or_default();
            if silent > bound {
                return None;
            }
            let marker = parse(&prompt(&e.path()))?;
            Some(Live { id, marker, silent })
        })
        .collect();
    found.sort_by(|a, b| a.id.cmp(&b.id));
    found
}

// The `subagents` directory of session `sid` under the config directory `config` (`$CLAUDE_CONFIG_DIR`, else `~/.claude`):
// `projects/<project>/<sid>/subagents`, the first project holding it by name; none where no project does or `sid` is empty.
#[must_use]
pub fn session_dir(config: &Path, sid: &str) -> Option<PathBuf> {
    if sid.is_empty() {
        return None;
    }
    let mut dirs: Vec<PathBuf> = std::fs::read_dir(config.join("projects"))
        .ok()?
        .filter_map(Result::ok)
        .map(|e| e.path().join(sid).join("subagents"))
        .filter(|p| p.is_dir())
        .collect();
    dirs.sort();
    dirs.into_iter().next()
}

#[cfg(test)]
mod tests;
