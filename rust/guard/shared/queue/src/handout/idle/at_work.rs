// WHETHER A BUILDER IS AT WORK IN A HELD TREE, one reading for the status line's count (the lane crate's `segment/active.rs`) and for
// what briefs a stopped task again ([`super::stopped`]):
// - a live `claude` process whose working directory lies in the tree: a headless builder's own ([`dirs`]). A compile or a shell left
//   running there is no builder, nor is a process elsewhere that names the tree;
// - or, for a session's in-process builder, whose process is the session's own, an event-log line carrying the tree as `tree` within
//   [`LIVE_S`], which only such a builder's lines do, unless its end is recorded since ([`super::hand`]).
// Recent lines of the task alone, or any process in the tree, would count a builder that has stopped at its context cap as at work.

use std::io::{Read as _, Seek as _, SeekFrom};
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use l7r_base::builder_pool::Tree;
use serde_json::Value;

// How recent, in seconds, an in-process builder's last event-log line must be for it to count as at work: past the 600 s a builder's
// longest foreground call runs before it writes its next line. The margin over that is a guess.
// PROCESS: GUESS
pub const LIVE_S: u64 = 900;

// How much of each recently written event file's end is read, in bytes: a guess, some sixteen times what five builders wrote in 15 minutes
// (`docs/process/audits/status-builders-active.md`).
// PROCESS: GUESS
pub const TAIL: u64 = 4 * 1024 * 1024;

// The working directory of each live `claude` process under `proc` (`/proc`); one gone meanwhile, or another user's, is skipped.
#[must_use]
pub fn dirs(proc: &Path) -> Vec<PathBuf> {
    std::fs::read_dir(proc)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .filter(|p| claude(&std::fs::read(p.join("cmdline")).unwrap_or_default()))
        .filter_map(|p| std::fs::read_link(p.join("cwd")).ok())
        .collect()
}

// Whether a process's arguments `cmdline`, a NUL after each, run `claude`: by that name, or as one of its installed versions
// (`.../claude/versions/2.1.354`). A zombie has none.
fn claude(cmdline: &[u8]) -> bool {
    let first = cmdline.split(|b| *b == 0).next().unwrap_or_default();
    let program = String::from_utf8_lossy(first);
    program.rsplit('/').next() == Some("claude") || program.contains("/claude/versions/")
}

// The trees of `held` a builder works in at `now`, `ended` those whose builder's end is recorded, `dirs` [`dirs`]'s.
#[must_use]
pub fn at_work<'a>(
    common: &Path,
    (dirs, now): (&[PathBuf], SystemTime),
    held: &'a [Tree],
    ended: &[PathBuf],
) -> Vec<&'a Tree> {
    let inside = |t: &Tree| dirs.iter().any(|d| d.starts_with(&t.tree));
    // the logs are read only where some tree has no process and no end
    let asked = |t: &Tree| !inside(t) && !ended.contains(&t.tree);
    let named = if held.iter().any(asked) {
        let since = now.checked_sub(Duration::from_secs(LIVE_S));
        carried(&events_dir(common), since.unwrap_or(SystemTime::UNIX_EPOCH))
    } else {
        Vec::new()
    };
    held.iter()
        .filter(|t| inside(t) || (asked(t) && named.contains(&t.tree)))
        .collect()
}

// The event log's directory: `L7R_EVENTS_DIR` over `<common>/l7r-events`, as its writer reads it (`event_log_hooks::log_path`).
fn events_dir(common: &Path) -> PathBuf {
    Some(l7r_base::env::var("L7R_EVENTS_DIR"))
        .filter(|e| !e.is_empty())
        .map_or_else(|| common.join("l7r-events"), PathBuf::from)
}

// The trees the lines stamped at `since` or later carry, of the event files modified since then.
fn carried(dir: &Path, since: SystemTime) -> Vec<PathBuf> {
    let at = since
        .duration_since(SystemTime::UNIX_EPOCH)
        .map_or(0.0, |d| d.as_secs_f64());
    let mut out = Vec::new();
    for entry in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        let path = entry.path();
        let modified = entry.metadata().and_then(|m| m.modified());
        if !modified.is_ok_and(|m| m >= since) || path.extension().is_none_or(|e| e != "jsonl") {
            continue;
        }
        let text = tail(&path).unwrap_or_default();
        let lines = text.lines().filter(|l| l.contains("\"tree\""));
        for v in lines.filter_map(|l| serde_json::from_str::<Value>(l).ok()) {
            let stamped = v["t"].as_str().and_then(l7r_base::iso::parse);
            if let Some(tree) = v["tree"].as_str().filter(|_| stamped >= Some(at)) {
                out.push(PathBuf::from(tree));
            }
        }
    }
    out
}

// The last [`TAIL`] bytes of `path`, its first line dropped where the read began inside one; none where it cannot be read.
fn tail(path: &Path) -> Option<String> {
    let mut f = std::fs::File::open(path).ok()?;
    let from = f.metadata().ok()?.len().saturating_sub(TAIL);
    f.seek(SeekFrom::Start(from)).ok()?;
    let mut bytes = Vec::new();
    f.read_to_end(&mut bytes).ok()?;
    let text = String::from_utf8_lossy(&bytes).into_owned();
    if from == 0 {
        return Some(text);
    }
    text.split_once('\n').map(|(_, rest)| rest.to_owned())
}

#[cfg(test)]
mod tests;
