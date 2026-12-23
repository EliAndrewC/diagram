// The search for a background run's launch, beside whose line the run's `BgEnd` is filed. The logs together run to hundreds of
// megabytes, and reading each whole to the one that holds the id took 1 to 5 seconds of a prompt's hook. So only the logs written
// within [`FRESH_SECS`] are read, and the last [`TAIL_BYTES`] of each before any whole log.

use std::io::{Read as _, Seek as _, SeekFrom};
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use serde_json::{Map, Value};

// A log not written for this long holds no launch that a notice can still end: the harness stops a shell's background run at two
// hours, and a day leaves room for a long agent's launch too.
// PROCESS: GUESS - a knob: well past the harness's ceiling, short enough to pass over the closed features' logs.
pub(super) const FRESH_SECS: u64 = 24 * 3600;

// How much of each log's end is read first: a launch is recent, and the busiest log grows by some 0.5 MB an hour.
// PROCESS: GUESS - a knob: hours of the busiest log's lines, a small read beside its whole.
pub(super) const TAIL_BYTES: u64 = 8 << 20;

// The line of the launching call for tool-use id `id`, and its log, at `now`: its `PreToolUse`, else its `PostToolUse`, in the
// first log under `dir` that holds one. Only the logs written within [`FRESH_SECS`] are read, the most recently written first. Each
// log's end is searched first, for the `PreToolUse` alone; only where none holds it is any log read whole. The id's text is looked
// for before any line is parsed.
pub(super) fn launch_line(
    dir: &Path,
    id: &str,
    now: SystemTime,
) -> Option<(PathBuf, Map<String, Value>)> {
    let needle = format!("\"id\":{}", Value::from(id));
    let since = now
        .checked_sub(Duration::from_secs(FRESH_SECS))
        .unwrap_or(UNIX_EPOCH);
    let mut logs: Vec<(SystemTime, PathBuf)> = std::fs::read_dir(dir)
        .ok()?
        .filter_map(Result::ok)
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|x| x == "jsonl"))
        .map(|p| {
            let at = p
                .metadata()
                .and_then(|m| m.modified())
                .unwrap_or(UNIX_EPOCH);
            (at, p)
        })
        .filter(|(at, _)| *at >= since)
        .collect();
    logs.sort_by(|a, b| b.0.cmp(&a.0));
    let tails = logs.iter().find_map(|(_, log)| {
        let hits = hits(log, TAIL_BYTES, &needle, id);
        start(&hits).map(|e| (log.clone(), e.clone()))
    });
    tails.or_else(|| {
        logs.into_iter().find_map(|(_, log)| {
            let hits = hits(&log, u64::MAX, &needle, id);
            start(&hits)
                .or_else(|| hits.iter().find(|e| is(e, "PostToolUse")))
                .cloned()
                .map(|e| (log, e))
        })
    })
}

// Whether `line` is the event `ev`.
fn is(line: &Map<String, Value>, ev: &str) -> bool {
    line.get("ev") == Some(&Value::from(ev))
}

// The launch's start among `hits`.
fn start(hits: &[Map<String, Value>]) -> Option<&Map<String, Value>> {
    hits.iter().find(|e| is(e, "PreToolUse"))
}

// The lines of `log`'s last `tail` bytes (a line cut at the tail's start left out) that name `id`, found by `needle` in the bytes;
// none where it cannot be read.
fn hits(log: &Path, tail: u64, needle: &str, id: &str) -> Vec<Map<String, Value>> {
    let Some(bytes) = read_tail(log, tail) else {
        return Vec::new();
    };
    let mut starts: Vec<usize> = memchr::memmem::find_iter(&bytes, needle.as_bytes())
        .map(|at| memchr::memrchr(b'\n', &bytes[..at]).map_or(0, |i| i + 1))
        .collect();
    starts.dedup();
    starts
        .into_iter()
        .filter_map(|from| {
            let end = memchr::memchr(b'\n', &bytes[from..]).map_or(bytes.len(), |i| from + i);
            serde_json::from_slice::<Map<String, Value>>(&bytes[from..end]).ok()
        })
        .filter(|e| e.get("id") == Some(&Value::from(id)))
        .collect()
}

// `log`'s last `tail` bytes, from the first whole line where the read starts within the file.
fn read_tail(log: &Path, tail: u64) -> Option<Vec<u8>> {
    let mut file = std::fs::File::open(log).ok()?;
    let from = file.metadata().ok()?.len().saturating_sub(tail);
    file.seek(SeekFrom::Start(from)).ok()?;
    let mut bytes = Vec::new();
    file.read_to_end(&mut bytes).ok()?;
    if from > 0 {
        let cut = memchr::memchr(b'\n', &bytes).map_or(bytes.len(), |i| i + 1);
        bytes.drain(..cut);
    }
    Some(bytes)
}

#[cfg(test)]
mod tests;
