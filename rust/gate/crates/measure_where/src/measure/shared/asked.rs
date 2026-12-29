// `SINCE=last`: a report that starts where the last one ended, so that nobody has to remember when they last asked.
//
// Each such report appends a line, `{"until": "<the window's end>", "asked": "<when>"}`, to `task-time-asked.log` beside the event logs.
// That directory is backed up and restored by `scripts/state-sync.sh`, and a restore appends the lines the local file lacks. So the file
// is only ever appended to, and is read by its GREATEST `until`: its last line may be an old one that a restore brought back. Its name
// does not end in `.jsonl`, because `all_logs` reads every such file as an event log.
//
// A report with any other `SINCE=` leaves the marker alone.

use std::io::Write as _;
use std::path::{Path, PathBuf};

use karo_text::layout::common_git_dir;
use serde_json::{json, Value};

// The marker's file; every tree of a repository shares one.
#[must_use]
pub fn marker(root: &Path) -> PathBuf {
    common_git_dir(root).join("karo-events/task-time-asked.log")
}

// Where the last `SINCE=last` report ended, `None` before the first.
#[must_use]
pub fn last(marker: &Path) -> Option<String> {
    std::fs::read_to_string(marker)
        .unwrap_or_default()
        .lines()
        .filter_map(|l| serde_json::from_str::<Value>(l).ok())
        .filter_map(|v| v.get("until").and_then(Value::as_str).map(str::to_owned))
        .max()
}

// Records that a report ended at `until`.
//
// # Errors
//
// The marker's directory or file cannot be written.
pub fn mark(marker: &Path, until: &str, asked: &str) -> std::io::Result<()> {
    marker.parent().map_or(Ok(()), std::fs::create_dir_all)?;
    let mut f = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(marker)?;
    writeln!(f, "{}", json!({"until": until, "asked": asked}))
}
