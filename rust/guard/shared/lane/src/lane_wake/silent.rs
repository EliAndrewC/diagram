// A BUILDER THE LANE'S RUNNER STARTED THAT HAS GONE SILENT (477 T515): a headless `claude -p` builder - a run-list builder (the
// lane's `dispatch/run.rs`, a `run-dispatch` move no `run-ended` move answers) or a batch's fix-up builder (the batch awaiting its
// fix-up, its last owing `owed` line moved and naming its tree) - whose process lives but whose transcript has not been written
// for [`SILENT_S`]. Its transcript is read by its tree: `claude -p` started in a pool tree writes under
// `<home>/.claude/projects/<the tree's path, each '/' and '.' a '-'>/` (its `<session>.jsonl` and its sub-agents' files in
// `<session>/subagents/`), and only that tree's builder starts a top-level session there - the session's own builders are its
// sub-agents and write under the coordinator's tree. Its silence counts from the later of that directory's newest write and its
// dispatch, so an older builder's files there never read as this one's. Read by the lane's runner, which ends such a builder and
// briefs its task again, and by the heartbeat's stall line, which names it (`super::heartbeat`).
//
// WHY: on 2026-12-14 from about 04:10Z DNS failed (the issue watch: `Temporary failure in name resolution`), and three runner
// builders (lane-469's fix-up r515, 477 T513, 487 T08) lived 5+ hours with no transcript write after ~04:10Z; lane-469 owed its
// fix-up 320 minutes, and nothing named the hung builder.
// GUARD_EDIT_OK: feature 477 T515 - adding an operation: a runner's builder whose transcript stands silent, read for the runner and the stall line

use std::path::Path;

use serde_json::Value;

use super::agent::{self, LOG, MOVED, PID};
use crate::lane_log::{Batch, BatchState};

// GUESS knob (`LANE_RUN_SILENT_S`; unresearched): the seconds a live builder's transcript may stand unwritten before it reads as
// silent - the agent-stall guard's stale bound for a session's sub-agent (`AGENT_STALE_S`, raised to 600 s by the task's words).
// A builder's longest quiet at work is one foreground call: the harness moves it to the background at 180 s, and a guard-held
// `make` runs at most 600 s ([`MAKING_S`] is added where a `make` runs under it).
// PROCESS: GUESS
pub const SILENT_S: f64 = 600.0;
// The knob's variable.
pub const KNOB: &str = "LANE_RUN_SILENT_S";
// GUESS knob (unresearched): the seconds added to the bound while a `make` runs under the builder - the 600,000 ms a guard lets a
// builder's foreground check run (`builder_confine_hooks/background.rs`), during which its transcript is not written.
// PROCESS: GUESS
pub const MAKING_S: f64 = 600.0;
// The move a run-list dispatch logs (the lane's `dispatch::run::DISPATCHED`).
pub const RUN_DISPATCHED: &str = "run-dispatch";
// The move a run-list builder's end logs (the lane's `dispatch::run::ENDED`).
pub const RUN_ENDED: &str = "run-ended";
// The field naming a builder's pool tree (the lane's `dispatch::builder::FIELD`).
pub const TREE: &str = "builder";

// The bound `env` names ([`KNOB`], seconds), else [`SILENT_S`]: a value that is no positive number is the default's.
#[must_use]
pub fn bound(env: &dyn Fn(&str) -> Option<String>) -> f64 {
    env(KNOB)
        .and_then(|v| v.trim().parse::<f64>().ok())
        .filter(|s| *s > 0.0)
        .unwrap_or(SILENT_S)
}

// A builder the runner started, as the lane's log names it.
#[derive(Debug, Clone, PartialEq)]
pub struct Builder {
    // What it works: a run-list task's name (`477 T513`), or `the fix-up of lane-469 (repair r515)`.
    pub work: String,
    // The task's name of a run-list builder; none for a fix-up builder.
    pub task: Option<String>,
    // The batch of a fix-up builder; none for a run-list builder.
    pub batch: Option<String>,
    pub pid: u32,
    // Its environment marker (the batch's id, or the run list's `run-<feature>-<task>`).
    pub marker: String,
    pub tree: String,
    pub agent_log: String,
    // When it was dispatched (epoch seconds; 0 where its line's time does not read).
    pub started: f64,
}

// One silent builder: the builder and when its transcript (or its dispatch) was last written, epoch seconds.
#[derive(Debug, Clone, PartialEq)]
pub struct Silent {
    pub builder: Builder,
    pub since: f64,
}

impl Silent {
    // Its words for a line at `now`: what it works, its tree and pid, and the minutes its transcript has stood unwritten.
    #[must_use]
    pub fn said(&self, now: f64) -> String {
        let b = &self.builder;
        format!(
            "the runner's builder for {} in {} (pid {}) has written no transcript for {:.0} minutes",
            b.work,
            b.tree,
            b.pid,
            (now - self.since).max(0.0) / 60.0
        )
    }
}

// A line's `utc` as epoch seconds, 0 where it does not read.
fn at(l: &Value) -> f64 {
    l["utc"]
        .as_str()
        .and_then(l7r_base::iso::parse)
        .unwrap_or(0.0)
}

// The builders of `lines` (the lane's log, its `batches` formed once by the caller, 477 T356) the runner started and has not
// seen end: each run-list dispatch no run-list end answers by its output file, and each batch awaiting its fix-up whose last
// owing `owed` line is moved and names a tree.
#[must_use]
pub fn builders(lines: &[Value], batches: &[Batch]) -> Vec<Builder> {
    let moved = |l: &Value, m: &str| l["event"] == "move" && l["move"] == m;
    let text = |v: &Value| v.as_str().unwrap_or_default().to_owned();
    let pid = |v: &Value| v.as_u64().and_then(|p| u32::try_from(p).ok());
    let mut out: Vec<Builder> = lines
        .iter()
        .filter(|d| moved(d, RUN_DISPATCHED))
        .filter(|d| {
            !lines
                .iter()
                .any(|e| moved(e, RUN_ENDED) && e[LOG] == d[LOG])
        })
        .filter_map(|d| {
            Some(Builder {
                work: text(&d["task"]),
                task: Some(text(&d["task"])),
                batch: None,
                pid: pid(&d[PID])?,
                marker: text(&d["marker"]),
                tree: text(&d[TREE]),
                agent_log: text(&d[LOG]),
                started: at(d),
            })
        })
        .collect();
    for b in batches
        .iter()
        .filter(|b| b.open() && b.state == BatchState::Fixing)
    {
        let line = b
            .lines
            .iter()
            .rev()
            .find(|x| x["event"] == "owed" && x[super::INFO] != true)
            .filter(|x| x[MOVED] == true && x[TREE].is_string());
        let Some(x) = line else { continue };
        let Some(p) = pid(&x[PID]) else { continue };
        let repair = x["repair"].as_str().unwrap_or("?");
        out.push(Builder {
            work: format!("the fix-up of {} (repair {repair})", b.id),
            task: None,
            batch: Some(b.id.clone()),
            pid: p,
            marker: b.id.clone(),
            tree: text(&x[TREE]),
            agent_log: text(&x[LOG]),
            started: at(x),
        });
    }
    out
}

// GUARD_EDIT_OK: feature 497 T40 - adding an operation: the repair a run-list dispatch's task names, read by the builder count
// The repair a run-list name serves (`486 T12 (repair r526)` -> `r526`), none for a task's own.
#[must_use]
pub fn repair_of(name: &str) -> Option<&str> {
    let at = name.find("(repair ")? + "(repair ".len();
    name[at..].split(')').next()
}

// The repairs of `lines` (the lane's log) whose last run-list dispatch no run-list end answers by its output file (497 T40): each
// one's builder was started by the runner's sweep and is at work, its end not yet said.
#[must_use]
pub fn repairs_sent(lines: &[Value]) -> Vec<String> {
    let mut last: std::collections::BTreeMap<&str, &Value> = std::collections::BTreeMap::new();
    for l in lines.iter().filter(|l| l["event"] == "move") {
        if l["move"] == RUN_DISPATCHED {
            if let Some(r) = l["task"].as_str().and_then(repair_of) {
                last.insert(r, &l[LOG]);
            }
        } else if l["move"] == RUN_ENDED {
            last.retain(|_, log| **log != l[LOG]);
        }
    }
    last.into_keys().map(str::to_owned).collect()
}

// The newest write (epoch seconds) of the transcripts of a session started in `tree`: the files under
// `<home>/.claude/projects/<tree's path, '/' and '.' each '-'>/`, three levels down (`<session>/subagents/<agent>.jsonl`); none
// where there are none.
#[must_use]
pub fn transcript_written(home: &Path, tree: &str) -> Option<f64> {
    let dir = home
        .join(".claude/projects")
        .join(tree.replace(['/', '.'], "-"));
    newest(&dir, 3)
}

// The newest file write under `dir`, `depth` levels down.
fn newest(dir: &Path, depth: u32) -> Option<f64> {
    let entries = std::fs::read_dir(dir).ok()?;
    entries
        .filter_map(Result::ok)
        .filter_map(|e| {
            let meta = e.metadata().ok()?;
            if meta.is_dir() {
                return (depth > 1).then(|| newest(&e.path(), depth - 1)).flatten();
            }
            let t = meta.modified().ok()?;
            Some(t.duration_since(std::time::UNIX_EPOCH).ok()?.as_secs_f64())
        })
        .reduce(f64::max)
}

// Each builder of `lines` (its `batches` formed) that lives (`proc`, by its pid and marker) and whose transcript under `home` has stood unwritten -
// counted from the later of its newest write and the builder's dispatch - for `bound` seconds or more at `now`.
#[must_use]
pub fn silent(
    (lines, batches): (&[Value], &[Batch]),
    proc: &Path,
    home: &Path,
    now: f64,
    bound: f64,
) -> Vec<Silent> {
    builders(lines, batches)
        .into_iter()
        .filter(|b| agent::lives(proc, u64::from(b.pid), &b.marker))
        .map(|b| {
            let since = transcript_written(home, &b.tree).map_or(b.started, |t| t.max(b.started));
            Silent { builder: b, since }
        })
        .filter(|s| now - s.since >= bound)
        .collect()
}

#[cfg(test)]
mod tests;
