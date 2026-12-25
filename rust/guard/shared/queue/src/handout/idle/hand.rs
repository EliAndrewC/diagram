// THE END OF A BUILDER THE RUN LIST DID NOT START: a builder the session dispatches is its subagent, so the lane's runner logs no
// `run-ended` of it, and a tree it leaves held - its hand-in refused, or its work waiting on another task - would count as a builder at
// work until the session freed it.
//
// So the builder-stop guard writes [`EVENT`] to the pool's log as such a builder stops ([`record`]): the tree its brief's marker
// names, when it started and its transcript. The tree is held idle from that end ([`ended`]) while both of these hold:
// - the end is the hold's own: the builder started at or after the hold's `since`, and no `brief` of the tree was made since it started. A
//   builder that handed in stops after its tree has gone to the next task, so the tree alone names no builder;
// - the builder has not gone on: its transcript has not moved more than [`MOVED_S`] past the end. A stop is often not the last: a message
//   or a notification wakes the builder, and from its next line its tree counts again. A transcript that cannot be read reads as not
//   moved: its session's files are gone.
// A headless builder's end is recorded too. A `claude -p` that the session, its stand-in or the runner started ends by its own session's
// Stop and never by a `SubagentStop`; its session's transcript is read as a subagent's is.
// A run-list builder's stop is recorded as well, but its end is read from the runner's move ([`super::ended`]).
// A builder killed without a stop leaves no end, and its hold counts.

use std::io::{BufRead as _, Write as _};
use std::path::Path;
use std::time::UNIX_EPOCH;

use l7r_base::builder_pool::Tree;
use l7r_lane_facts::builder_brief::parse;
use serde_json::{json, Value};

// The event, in the pool's log, of a builder's end.
pub const EVENT: &str = "builder-ended";

// How far past its recorded end a builder's transcript may move and the end still stand, in seconds: a guess. Of some 190 builders'
// transcripts none moved after its last stop, so any small allowance does.
// PROCESS: MEASURED_MAX_BUILDERS.idle_hold_uncounted
pub const MOVED_S: f64 = 30.0;

// The builder whose own transcript is `transcript` stopped at `now` (seconds since the epoch): its [`EVENT`] line appended to the
// pool's log under `common`, where its prompt holds a brief's marker and that marker's tree is still held since before it started.
// Nothing for any other agent, a tree handed on meanwhile, or a write that fails (the hook never refuses for it).
pub fn record(common: &Path, transcript: &Path, now: u64) {
    let Some(marker) = parse(&l7r_lane_facts::context::brief(transcript)) else {
        return;
    };
    let line = json!({
        "utc": l7r_base::iso::utc(now),
        "event": EVENT,
        "tree": marker.tree,
        "detail": format!("{} {}", marker.feature, marker.task),
        "started": started(transcript),
        "transcript": transcript,
    });
    let trees = l7r_base::builder_pool::read(common);
    if trees.iter().any(|t| of_hold(&line, t).is_some()) {
        let _ = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(common.join(l7r_base::names::POOL_LOG))
            .and_then(|mut f| f.write_all(format!("{line}\n").as_bytes()));
    }
}

// When the builder whose own transcript is `transcript` started: its first row that carries a time - a subagent's prompt, or a headless
// session's first queue row, which stands after rows that carry none; null where none of its first [`ROWS`] does.
fn started(transcript: &Path) -> Value {
    let rows = std::fs::File::open(transcript).map(|f| std::io::BufReader::new(f).lines());
    rows.into_iter()
        .flatten()
        .take(ROWS)
        .map_while(Result::ok)
        .filter_map(|l| serde_json::from_str::<Value>(&l).ok())
        .find_map(|r| r.get("timestamp").cloned())
        .unwrap_or_default()
}

// How many rows [`started`] reads: a guess, four times the rows without a time that stood first in the headless transcripts looked at.
// PROCESS: GUESS
const ROWS: usize = 16;

// When the builder of the end `line` started, where it worked the hold `t`: the hold's tree, and a start at or after its `since`.
fn of_hold(line: &Value, t: &Tree) -> Option<f64> {
    let since = l7r_base::iso::parse(&t.since).filter(|_| !t.free())?;
    let ours = line["event"] == EVENT && line["tree"] == t.tree.display().to_string();
    let started = line["started"].as_str().filter(|_| ours)?;
    l7r_base::iso::parse(started).filter(|s| *s >= since)
}

// The time (as written) of the last recorded end of the hold `t` by the pool's log `pool`, where it stands (the module's doc).
#[must_use]
pub fn ended(pool: &[Value], t: &Tree) -> Option<String> {
    let of = |l| Some((l, of_hold(l, t)?));
    let (end, started): (&Value, f64) = pool.iter().rev().find_map(of)?;
    let at = |l: &Value| l["utc"].as_str().and_then(l7r_base::iso::parse);
    let tree = t.tree.display().to_string();
    let briefed = pool.iter().any(|l| {
        l["event"] == "brief" && l["tree"] == tree.as_str() && at(l).is_some_and(|b| b >= started)
    });
    let last = at(end)? + MOVED_S;
    let on = end["transcript"]
        .as_str()
        .and_then(|p| moved(Path::new(p)))
        .is_some_and(|m| m > last);
    let utc = end["utc"].as_str().filter(|_| !briefed && !on)?;
    Some(utc.to_owned())
}

// When the file at `path` last moved, in seconds since the epoch; none where it cannot be read.
pub(super) fn moved(path: &Path) -> Option<f64> {
    let at = std::fs::metadata(path).and_then(|m| m.modified());
    let since = at.ok()?.duration_since(UNIX_EPOCH).ok()?;
    Some(since.as_secs_f64())
}

#[cfg(test)]
mod tests;
