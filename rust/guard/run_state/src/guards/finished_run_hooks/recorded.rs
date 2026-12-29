// The finished runs a tree's gate recorded: `make done` names each in the tree's git dir (`last-run-record`, one path a line, oldest
// first, written by `karo-gate log run`).

use std::path::Path;

use serde_json::{json, Value};

use karo_event_log::guards::event_log_hooks::own_git_dir;

use super::{human, Said};

// One recorded run.
struct Run {
    path: String,
    name: String,
    target: String,
    result: String,
    seconds: String,
    // When it ended, where its record says.
    at: Option<i64>,
}

fn read(path: &Path) -> Option<Run> {
    let text = std::fs::read_to_string(path).ok()?;
    let doc: Value = serde_json::from_str(&text).unwrap_or(Value::Null);
    let get = |k: &str| {
        doc.get(k).map_or_else(String::new, |v| {
            v.as_str().map_or_else(|| v.to_string(), str::to_owned)
        })
    };
    Some(Run {
        path: path.display().to_string(),
        name: path.file_name()?.to_string_lossy().into_owned(),
        target: get("target"),
        result: get("result"),
        seconds: get("seconds"),
        at: crate::guards::measure_hooks::parse_utc(&get("utc")),
    })
}

// The tree's recorded runs, oldest first. The store of run records is shared by the clone's trees, so its newest is another tree's
// run as often as not; a tree that names none is told of none.
// PROCESS: FINISHED_RUN_REPORTED.own_tree_run
fn runs(clone: &Path) -> Vec<Run> {
    std::fs::read_to_string(own_git_dir(clone).join("last-run-record"))
        .unwrap_or_default()
        .lines()
        .filter_map(|p| read(Path::new(p.trim())))
        .collect()
}

// Each run after the last one told, newest first, when each ended, by which the session's own launch of it is known (`background`),
// and the mark that tells them. The mark names the newest and is the tree's, kept in its own git dir, since the runs are; one that
// names no listed run (the list is cut at its newest) leaves every one untold.
// PROCESS: FINISHED_RUN_REPORTED.told_once
pub(super) fn report(clone: &Path, now: i64) -> (Vec<Said>, Vec<i64>, Vec<Value>) {
    let seen = own_git_dir(clone).join("finished-run.seen");
    let told = std::fs::read_to_string(&seen).unwrap_or_default();
    let all = runs(clone);
    let from = all
        .iter()
        .rposition(|r| r.name == told)
        .map_or(0, |i| i + 1);
    let fresh = &all[from..];
    let mark = fresh.last().map(|r| json!({"file": seen, "text": r.name}));
    let newest_first = fresh.iter().rev().enumerate();
    let said = newest_first.map(|(i, r)| {
        if i > 0 {
            earlier(r, now)
        } else {
            newest(r, now)
        }
    });
    (
        said.collect(),
        fresh.iter().filter_map(|r| r.at).collect(),
        mark.into_iter().collect(),
    )
}

// A run with a later one said above it: its result is not the tree's state, so where to read of it is all that is owed.
fn earlier(r: &Run, now: i64) -> Said {
    let (target, result, seconds, path) = (&r.target, &r.result, &r.seconds, &r.path);
    let when = human(r.at.map_or(0, |at| now - at));
    let run = format!("`make {target}`, an earlier run, finished {when} ago: {result} ({seconds}s). Its record: {path}");
    Said {
        line: format!("finished-run: {run}"),
        beside: format!("Another run, {run}"),
    }
}

fn newest(r: &Run, now: i64) -> Said {
    let (target, result, seconds, path) = (&r.target, &r.result, &r.seconds, &r.path);
    let when = human(r.at.map_or(0, |at| now - at));
    let line = if result == "green" || result == "already-verified" {
        format!("finished-run: `make {target}` finished {when} ago: {result} ({seconds}s). It is NOT still running.")
    } else {
        format!("finished-run: `make {target}` finished {when} ago and it is {result} ({seconds}s) - NOT still running. Read its record before you report on it: {path}")
    };
    Said {
        line,
        beside: format!("Another run, `make {target}`, finished {when} ago: {result} ({seconds}s). Read its record before you report on it: {path}"),
    }
}
