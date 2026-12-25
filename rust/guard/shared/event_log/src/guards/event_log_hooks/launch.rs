// The search for a background run's launch, beside whose line the run's `BgEnd` is filed. Each launch's log is kept as the launch
// returns ([`keep`]), so that the notice reads the end of that one log ([`kept`]). Only a launch that was not kept is searched for,
// in the last [`TAIL_BYTES`] of each log written within [`FRESH_SECS`]: that reads hundreds of megabytes while the prompt waits,
// some seconds of it on a busy disk, so it is the exception.

use std::io::{Read as _, Seek as _, SeekFrom, Write as _};
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use serde_json::{json, Map, Value};

use super::{dispatches, text_of, truthy};

// A log not written for this long holds no launch that a notice can still end: the harness stops a shell's background run at two
// hours, and a day leaves room for a long agent's launch too.
// PROCESS: GUESS - a knob: well past the harness's ceiling, short enough to pass over the closed features' logs.
pub(super) const FRESH_SECS: u64 = 24 * 3600;

// How much of each log's end is read for a launch that was not kept.
// PROCESS: GUESS - a knob: hours of the busiest log's lines, a small read beside its whole.
pub(super) const TAIL_BYTES: u64 = 8 << 20;

// How much of a kept launch's log is read first, each further step [`STEP_GROWTH`] times the last until the launch is in it. Of
// 7,077 runs over six days, half ended within 42 KB of their launch, nine in ten within 283 KB, and the farthest at 20 MB.
// PROCESS: GUESS - a knob: one small read for most runs.
const FIRST_STEP: u64 = 256 << 10;
// PROCESS: GUESS - a knob: two or three reads reach the farthest launches.
const STEP_GROWTH: u64 = 4;

// The tools whose every call that returns is a background run's launch, though its answer has no `backgroundTaskId`. An agent's
// notice writes no end, and its launch is kept so that the notice is told apart without a search.
const LAUNCHERS: [&str; 3] = ["Agent", "Monitor", "Workflow"];

// The file of session `sid`'s launches, beside its Agent calls: a row `{id, log}` each, `log` the name of the log that holds the
// launch's lines.
fn file(events: &Path, sid: &str) -> Option<PathBuf> {
    Some(dispatches::path(events, sid)?.with_extension("runs"))
}

// Keep the log `log` that a background run's launch was written to, where `payload` is that launch's return; any other payload,
// and a write that fails, is nothing.
pub(super) fn keep(events: &Path, payload: &Value, log: &Path) {
    let launched = text_of(payload.get("hook_event_name")) == "PostToolUse"
        && (LAUNCHERS.contains(&text_of(payload.get("tool_name")).as_str())
            || payload
                .pointer("/tool_response/backgroundTaskId")
                .is_some_and(truthy));
    if !launched {
        return;
    }
    let sid = text_of(payload.get("session_id"));
    let (Some(to), Some(name)) = (file(events, &sid), log.file_name()) else {
        return;
    };
    let row = json!({"id": text_of(payload.get("tool_use_id")), "log": name.to_string_lossy()});
    let _ = to.parent().map(std::fs::create_dir_all);
    let _ = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&to)
        .and_then(|mut f| f.write_all(format!("{row}\n").as_bytes()));
}

// The start of the launch `id` of session `sid` and its log, by the log kept for it; None where none was kept, or where that log
// does not hold the start (`make events-refile` moves lines between logs).
fn kept(events: &Path, sid: &str, id: &str) -> Option<(PathBuf, Map<String, Value>)> {
    let needle = needle(id);
    let rows = hits(&file(events, sid)?, u64::MAX, &needle, id);
    let log = events.join(rows.last()?.get("log")?.as_str()?);
    let size = log.metadata().ok()?.len();
    let mut step = FIRST_STEP;
    loop {
        if let Some(e) = start(&hits(&log, step, &needle, id)) {
            return Some((log, e.clone()));
        }
        if step >= size {
            return None;
        }
        step = step.saturating_mul(STEP_GROWTH);
    }
}

// The line of the launching call for tool-use id `id` of session `sid`, and its log, at `now`: the kept one ([`kept`]), else the one
// the logs' ends hold ([`searched`]).
pub(super) fn launch_line(
    dir: &Path,
    sid: &str,
    id: &str,
    now: SystemTime,
) -> Option<(PathBuf, Map<String, Value>)> {
    kept(dir, sid, id).or_else(|| searched(dir, id, now))
}

// How a log's line names the call `id`.
fn needle(id: &str) -> String {
    format!("\"id\":{}", Value::from(id))
}

// The launch `id` in the last [`TAIL_BYTES`] of the logs under `dir` written within [`FRESH_SECS`] of `now`, the most recently
// written first: the first `PreToolUse`, else the first `PostToolUse`. The id's text is looked for before any line is parsed.
fn searched(dir: &Path, id: &str, now: SystemTime) -> Option<(PathBuf, Map<String, Value>)> {
    let needle = needle(id);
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
    let mut end = None;
    for (_, log) in logs {
        let hits = hits(&log, TAIL_BYTES, &needle, id);
        if let Some(e) = start(&hits) {
            return Some((log, e.clone()));
        }
        end = end.or_else(|| {
            let e = hits.iter().find(|e| is(e, "PostToolUse"))?;
            Some((log, e.clone()))
        });
    }
    end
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
