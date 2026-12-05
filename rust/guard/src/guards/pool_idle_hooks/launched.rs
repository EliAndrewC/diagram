//! A LANE-WAIT THE TRANSCRIPT SAYS STILL RUNS (470 T33): `/proc` alone is read a moment too late. On 2026-12-02 the coordinator's
//! `make -C <clone> -s lane-wait` (bdiqxf6em, pid 2370469) read lane-84's 05:38:19Z owed line and exited; the Stop's block was
//! recorded 05:38:24.865Z, the task's completion notice 05:38:26.5Z - so pool-idle, reading `/proc` after the make had gone, said "no
//! make lane-wait of this clone runs" while the harness's notice that wakes the session was already on its way, a wasted wake of the
//! whole context. A background Bash call of this session that runs the clone's `make lane-wait` and has no notice yet (its
//! `backgroundTaskId` read by `set_down_hooks::still_running`, the reading `finished-run` makes) counts as the wait running.
// GUARD_EDIT_OK: feature 470 T33 - fixing a guard that fires on correct work: a lane-wait whose notice is on its way read as none

use std::collections::HashSet;
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};

use serde_json::Value;

use crate::guards::set_down_hooks::still_running;
use crate::guards::stall_watchdog_hooks::pass;
use crate::shared::shape::shlex;

/// A request blob re-emits the history sent to the model, a call's copy among it: not read (as `set_down_hooks` reads none).
const BLOB: &[u8] = br#"{"type":"api-request-blob""#;

/// How many of the latest launches are asked whether they still run, newest first: each ask reads the transcript again, and a
/// coordinator starts a wait only once the last has delivered (a CONVENTION).
const NEWEST: usize = 3;

/// Whether the session's transcript holds a background Bash call running a `make lane-wait` of `clone` that has not yet ended.
pub(crate) fn launched(transcript: &Path, clone: &Path) -> bool {
    running(transcript, clone).is_some()
}

// GUARD_EDIT_OK: feature 468 T216 - the running wait's task id, which a second start's refusal names
/// The background task id of the newest such call still running, if any.
pub(crate) fn running(transcript: &Path, clone: &Path) -> Option<String> {
    let Ok(file) = File::open(transcript) else {
        return None;
    };
    let mut reader = BufReader::new(file);
    let (mut calls, mut tasks) = (HashSet::new(), Vec::new());
    let mut raw = Vec::new();
    while reader.read_until(b'\n', &mut raw).unwrap_or(0) > 0 {
        let line = String::from_utf8_lossy(&raw);
        let wanted = line.contains("lane-wait") || line.contains("backgroundTaskId");
        if !raw.starts_with(BLOB) && wanted {
            if let Ok(record) = serde_json::from_str::<Value>(&line) {
                calls.extend(waits_called(&record, clone));
                tasks.extend(started(&record, &calls));
            }
        }
        raw.clear();
    }
    // GUARD_EDIT_OK: feature 468 T216 - the newest running task's id returned, not only whether one runs
    tasks
        .into_iter()
        .rev()
        .take(NEWEST)
        .find(|t| still_running(transcript, t).unwrap_or(false))
}

/// The record's content blocks.
fn blocks(record: &Value) -> impl Iterator<Item = &Value> {
    record
        .pointer("/message/content")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
}

/// The ids of a record's background Bash calls that run a `make lane-wait` of `clone`, the record's `cwd` their start.
fn waits_called(record: &Value, clone: &Path) -> Vec<String> {
    let cwd = Path::new(record["cwd"].as_str().unwrap_or_default());
    blocks(record)
        .filter(|b| b["type"] == "tool_use" && b["name"] == "Bash")
        .filter(|b| b["input"]["run_in_background"] == true)
        .filter(|b| {
            runs_wait(
                b["input"]["command"].as_str().unwrap_or_default(),
                cwd,
                clone,
            )
        })
        .filter_map(|b| b["id"].as_str().map(str::to_owned))
        .collect()
}

/// The background task ids a record's results give the calls of `calls`.
fn started(record: &Value, calls: &HashSet<String>) -> Vec<String> {
    let Some(task) = record
        .pointer("/toolUseResult/backgroundTaskId")
        .and_then(Value::as_str)
    else {
        return Vec::new();
    };
    let ours = blocks(record).any(|b| {
        b["type"] == "tool_result"
            && b["tool_use_id"]
                .as_str()
                .is_some_and(|id| calls.contains(id))
    });
    if ours {
        vec![task.to_owned()]
    } else {
        Vec::new()
    }
}

/// Whether `command`, run in `cwd`, runs a `make lane-wait` whose directory lies in `clone`: its words split at `|`, `||`, `&&`, `;`
/// and `&`, a redirection and a leading `VAR=` word dropped, a `cd <dir>` before it moving where it runs, its `-C <dir>` (or
/// `--directory <dir>`) taken from there.
// GUARD_EDIT_OK: feature 468 T216 - the matcher shared with a second start's refusal (`again`)
pub(crate) fn runs_wait(command: &str, cwd: &Path, clone: &Path) -> bool {
    let Some(words) = shlex(command) else {
        return false;
    };
    let mut at: PathBuf = cwd.to_path_buf();
    let mut found = false;
    for piece in words.split(|w| ["|", "||", "&&", ";", "&"].contains(&w.as_str())) {
        // a redirection dropped, and its target where it stands as the next word (`> /dev/null`)
        let mut bare = Vec::new();
        let mut target = false;
        for w in piece {
            let redirect = w.contains(['>', '<']);
            if !redirect && !target {
                bare.push(w.clone());
            }
            target = redirect && w.ends_with(['>', '<']);
        }
        let argv: Vec<String> = bare
            .into_iter()
            .skip_while(|w| w.contains('=') && !w.starts_with('-'))
            .collect();
        match argv.as_slice() {
            [cd, dir] if cd == "cd" => at = at.join(dir),
            _ if pass::lane_wait_make(&argv) => {
                let dir = argv
                    .windows(2)
                    .filter(|p| p[0] == "-C" || p[0] == "--directory")
                    .fold(at.clone(), |d, p| d.join(&p[1]));
                found = found || dir.starts_with(clone);
            }
            _ => {}
        }
    }
    found
}

#[cfg(test)]
mod tests;
