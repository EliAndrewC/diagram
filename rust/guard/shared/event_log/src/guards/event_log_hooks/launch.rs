// GUARD_EDIT_OK: 501 T08 - the launch line's search bounded to the logs written lately and their tails first, the line found unchanged
// A BACKGROUND RUN'S LAUNCH, FOUND FAST (501 T08): the search [`launch_line`] makes for the line a completion notice's `BgEnd` is
// filed beside reads only the logs written within [`FRESH_SECS`], and the last [`TAIL_BYTES`] of each before any whole log. WHY:
// it read every log under `l7r-events` whole, most recent first, to the one holding the id - 81 logs, 756 MB, the largest 117 MB
// (2026-12-21) - and every slow event-log-hooks row of a prompt from 2026-12-20T05:00Z to 12-21 15:13Z checked so far (1.06 to
// 5.07 s) was a prompt carrying a `BgEnd` (the rows' seconds against the logs' `BgEnd` lines, 2026-12-21).

use std::io::{Read as _, Seek as _, SeekFrom};
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use serde_json::{Map, Value};

// A log not written for this long holds no launch the notice can end: a shell's background run is stopped at two hours (the
// harness's 7,200,000 ms ceiling), so a day leaves a long agent's launch room too.
// PROCESS: GUESS - a knob: well past the harness's ceiling, short enough to pass over the closed features' logs.
pub(super) const FRESH_SECS: u64 = 24 * 3600;

// The tail of each log read first: a launch is recent, and some 0.5 MB an hour reaches the busiest log (477's, 117 MB from
// 2026-12-09 to 12-21).
// PROCESS: GUESS - a knob: hours of the busiest log's lines, a small read beside its whole.
pub(super) const TAIL_BYTES: u64 = 8 << 20;

// The launching call's line for tool-use id `id` and its log, at `now`: the `PreToolUse` (its start), else the `PostToolUse`, in
// the first of the logs under `dir` written within [`FRESH_SECS`] that holds one, the most recently written first (the launch is
// recent). Each log's tail is searched first; only where no tail holds the start is any log read whole. Each read is scanned for
// the id's text before any line of it is parsed.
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
