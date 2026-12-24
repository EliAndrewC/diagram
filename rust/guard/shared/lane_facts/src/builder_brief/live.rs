// The session's live builders: each agent of a session whose prompt holds a brief's marker and whose own transcript moved within a bound.
// They are read from the session's `subagents` directory itself, never from what the session's transcript reads as running or from which
// tasks read as in progress: a builder whose task is ticked while it still works is in neither, and a second builder would be briefed into
// the tree it holds. `make builder-status` names these, and `make builder-brief` refuses a hand brief into a tree one of them holds.

use std::fs::File;
use std::io::{BufRead as _, BufReader};
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use serde_json::Value;

use super::{parse, Marker};

// How long a builder's transcript may be silent and its builder still read as alive, in seconds: the same as the idle check's stall bound
// (`set_down_hooks::stalls::STALL_SECS`), about twice the longest silence measured of an agent at work.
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

// The first record of an agent's own transcript, which holds its prompt and the time it started; null where the file or the line cannot be
// read.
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

// An agent's prompt: the text of its own transcript's first record (a string, or its first text block); "" where it has none.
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
