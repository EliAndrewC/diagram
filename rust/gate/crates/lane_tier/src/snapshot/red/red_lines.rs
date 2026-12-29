// The red lines of one run, from the clone's event logs.
//
// A run's checks write their Phase lines under no feature of their own, so any log may hold them. A log is only ever added to, each line
// once its step has ended, so a log last written before the run began holds none of its lines and is not opened. In one that is, a line
// whose step ended before the run began is dropped on its text and never parsed. No log is read from its end alone: its lines are not in
// the order of their times, since a waiting step's line and a copied log's come late.
//
// WHY: until 525 T08 every log was read whole for each failed run, and again for each red part of it. On 2026-12-25 that was 115 logs,
// 1,088 MB and 1.1 million lines parsed, where 9 logs had been written in the last quarter hour.

use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use serde_json::Value;

use crate::tier::lines;

// The events directory of the clone's common git directory (`event_log_hooks::log_path_in` with no `KARO_EVENTS_DIR`).
const EVENTS_DIR: &str = "karo-events";

// GUESS: how long before the run began a log may have been last written and still be read. A file's time is taken from a coarser clock than
// a line's, by some milliseconds; the rest is for a clock set back while the run went on.
// PROCESS: NONE - the slack between two clocks of one machine
const SLACK: Duration = Duration::from_secs(60);

// The bytes read from a log at once.
// PROCESS: NONE - a read buffer's size
const BUFFER: usize = 1 << 20;

// The red Phase lines of the clone's event logs inside `span` (`red.rs`'s doc, step 1), the only lines of them that
// [`crate::attribute::reds`] reads. A line is read at a time and every other dropped as it is read: the logs run to hundreds of
// megabytes, and all of them parsed and held at once takes the tier's runner past a gigabyte, which the allocator keeps until the
// runner's next exec.
pub(super) fn events(common: &Path, span: (&str, &str)) -> Vec<Value> {
    let mut out = Vec::new();
    for f in written_since(&common.join(EVENTS_DIR), span.0) {
        out.extend(red_lines(&f, span));
    }
    // the lines of a run made again because its drive went away are no reds of the snapshot's
    // PROCESS: BUILD_CACHE_OUTLIVES_CONTAINER.lost_drive_is_no_red
    let lost = lines(common);
    let lost: Vec<&Value> = lost
        .iter()
        .filter(|l| l["event"] == super::super::DRIVE_LOST)
        .collect();
    let text = |v: &Value| v.as_str().unwrap_or_default().to_owned();
    out.retain(|e| {
        let (t0, t1) = (text(&e["t0"]), text(&e["t1"]));
        !lost
            .iter()
            .any(|l| l["tree"] == e["clone"] && t0 >= text(&l["t0"]) && t1 <= text(&l["t1"]))
    });
    out
}

// The logs of `dir` written since `began`, by name; all of them where `began` is no time.
fn written_since(dir: &Path, began: &str) -> Vec<PathBuf> {
    let since = karo_os::iso::parse(began)
        .and_then(|s| Duration::try_from_secs_f64(s).ok())
        .map_or(SystemTime::UNIX_EPOCH, |s| {
            SystemTime::UNIX_EPOCH + s.saturating_sub(SLACK)
        });
    let mut files: Vec<PathBuf> = std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .filter_map(Result::ok)
        // a log whose time cannot be read is read
        .filter(|e| {
            let written = e.metadata().and_then(|m| m.modified());
            written.map_or(true, |t| t >= since)
        })
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|x| x == "jsonl"))
        .collect();
    files.sort();
    files
}

// The red Phase lines of the log `file` inside `span`.
fn red_lines(file: &Path, span: (&str, &str)) -> Vec<Value> {
    let Ok(f) = std::fs::File::open(file) else {
        return Vec::new();
    };
    let mut log = BufReader::with_capacity(BUFFER, f);
    let mut out = Vec::new();
    let mut line = Vec::new();
    while log.read_until(b'\n', &mut line).is_ok_and(|n| n > 0) {
        let red = std::str::from_utf8(&line)
            .ok()
            .filter(|l| l.contains("Phase") && !ended_before(l, span.0))
            .and_then(|l| serde_json::from_str::<Value>(l).ok())
            .filter(|e| red_in(e, span));
        out.extend(red);
        line.clear();
    }
    out
}

// Whether the text of `line` says its step ended before `began`; no where it gives no end in the form the logs are written in.
fn ended_before(line: &str, began: &str) -> bool {
    line.split_once("\"t1\":\"")
        .and_then(|(_, rest)| rest.split_once('"'))
        .is_some_and(|(t1, _)| t1 < began)
}

// A red Phase line whose `t0` and `t1` lie inside `span` (`attribute`'s own test of a span, its tree's left to it).
fn red_in(e: &Value, span: (&str, &str)) -> bool {
    let t1 = e["t1"].as_str().unwrap_or_default();
    e["ev"] == "Phase"
        && e["code"] != 0
        && e["cut"] != true
        && e["t0"].as_str().unwrap_or_default() >= span.0
        && !t1.is_empty()
        && t1 <= span.1
}

#[cfg(test)]
mod tests;
