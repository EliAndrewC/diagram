// `make standard-change`: the standard 4-line change, built by real builders from the taking of a tree to its commit on `staging`, each
// step's seconds. With `RUNS=<n>` the target files the change [`TASK`] n times and starts a builder on each (`scripts/make/measure.mk`);
// a trial's hand-in keeps its code off `staging` (`land_hand_in/src/hand_in/trial.rs`). Without it, this report: every run
// finished since a time, or the finished tasks `TASKS=` names, whatever they changed.
//
// A run lasts from its last `take` line of the pool's log to its last `done` line, which the hand-in writes once `staging` has moved. Every
// second of it is given to one step: the time up to a message of the builder's is its model's, the time up to a tool's answer that tool's.
// So the steps add up to the whole. A call that runs beside another takes only the time it adds.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::Path;

use karo_os::iso;
use serde_json::Value;

use super::model_trial::{records_of, text_of};
use super::reads::{every_transcript, git};
use crate::Reply;

// The standard change's task, its text and the field that makes it a trial: what `RUNS=` files.
// No `.md`: a tool build is not keyed by one, so an edit of the text would leave the tool there running (test-karo-gate.13.sh).
pub const TASK: &str = include_str!("standard_change/task.txt");
const FIELD: &str = "^trial: standard-change$";
const STEPS: [&str; 9] = [
    "tree taken, to the builder's first word",
    "the model, before its first edit",
    "the model, after it",
    "reading and other calls",
    "edits",
    "make builder-checks, rust-test",
    "make decide and the plan review",
    "make builder-done, to staging",
    "other make targets",
];
const USAGE: &str = "usage: make standard-change [RUNS=<n>] [SINCE=<ISO UTC>] [TASKS=\"S1 S2\"]\n";

// The step a tool's call belongs to.
fn step_of(call: &Value) -> usize {
    let cmd = call["input"]["command"].as_str().unwrap_or_default();
    let has = |words: &[&str]| words.iter().any(|w| cmd.contains(w));
    if has(&["make builder-done"]) {
        7
    } else if has(&["make builder-checks", "make rust-test", "make crate-checks"]) {
        5
    } else if has(&["make decide", "make plan-delta", "make wait-reply"]) || call["name"] == "Agent"
    {
        6
    } else if has(&["<<", "sed -i"]) || call["name"] == "Edit" || call["name"] == "Write" {
        4
    } else if has(&["make "]) {
        8
    } else {
        3
    }
}

// The seconds of each step of the run `records` tells, between `from` and `to`.
fn steps(records: &[Value], (from, to): (f64, f64)) -> [f64; 9] {
    let (mut out, mut at) = ([0.0; 9], from);
    let mut calls: BTreeMap<&str, usize> = BTreeMap::new();
    let (mut begun, mut edited) = (false, false);
    for r in records {
        let when = r["timestamp"].as_str().and_then(iso::parse);
        let (Some(when), true) = (when, r["type"] == "user" || r["type"] == "assistant") else {
            continue;
        };
        let parts = r["message"]["content"].as_array();
        let mut parts = parts.into_iter().flatten();
        let step = if r["type"] == "assistant" {
            let step = if !begun {
                0
            } else if edited {
                2
            } else {
                1
            };
            begun = true;
            for part in parts.filter(|p| p["type"] == "tool_use") {
                let of = step_of(part);
                edited |= of == 4;
                calls.insert(part["id"].as_str().unwrap_or_default(), of);
            }
            step
        } else {
            let id = parts.find_map(|p| p["tool_use_id"].as_str());
            // a word that answers no call, the brief first of all, is the waiting's
            id.and_then(|id| calls.get(id).copied())
                .unwrap_or(if begun { 3 } else { 0 })
        };
        let upto = when.min(to);
        if upto > at {
            out[step] += upto - at;
            at = upto;
        }
    }
    // the hand-in's own answer comes after its line on the pool's log; a transcript that ends early leaves its rest here
    out[7] += (to - at).max(0.0);
    out
}

// A run's tree, start and end, of the lines `log` holds of the task `id`; none where it is not handed in.
fn span(log: &[Value], id: &str) -> Option<(String, f64, f64)> {
    let detail = format!("standalone {id}");
    let last = |event: &str| {
        let mut lines = log.iter().rev();
        lines.find(|l| l["event"] == event && l["detail"] == detail.as_str())
    };
    let utc = |l: &Value| l["utc"].as_str().and_then(iso::parse);
    let (take, done) = (last("take")?, last("done")?);
    let (from, to) = (utc(take)?, utc(done)?);
    let tree = take["tree"].as_str()?.rsplit('/').next()?.to_owned();
    (to > from).then_some((tree, from, to))
}

// The steps of the task `id`'s run; none where it is not finished or its transcript is gone.
fn run(projects: &Path, log: &[Value], id: &str) -> Option<(f64, [f64; 9])> {
    let (tree, from, to) = span(log, id)?;
    let (dir, brief) = (
        format!("-{tree}/"),
        format!("BUILDER-BRIEF standalone {id} "),
    );
    let ours = |p: &Path| {
        let at = std::fs::metadata(p).and_then(|m| m.modified()).ok();
        let at = at.and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok());
        p.to_string_lossy().contains(&dir) && at.is_some_and(|t| t.as_secs_f64() >= from)
    };
    let found = every_transcript(projects, ours);
    let mut found = found.iter().map(|p| records_of(p));
    let records = found.find(|records| {
        let first = records.iter().find(|r| r["type"] == "user");
        first.is_some_and(|r| text_of(&r["message"]["content"]).starts_with(&brief))
    })?;
    Some((from, steps(&records, (from, to))))
}

// The middle one of `of`, of two middle ones their mean.
fn middle(of: &[f64]) -> f64 {
    let mut of = of.to_vec();
    of.sort_by(f64::total_cmp);
    let half = of.len() / 2;
    if of.len() % 2 == 1 {
        of[half]
    } else {
        f64::midpoint(of[half - 1], of[half])
    }
}

// A time as the report's cells hold it. The standard change is made to this function, and never lands: leave it as it is.
fn shown(seconds: f64) -> String {
    format!("{seconds:.0} s")
}

// The table of `runs`, the slowest step first.
fn table(runs: &[(String, [f64; 9])]) -> String {
    let row = |name: &str, of: &[f64]| {
        let least = of.iter().copied().fold(f64::INFINITY, f64::min);
        let most = of.iter().copied().fold(0.0, f64::max);
        let mut line = format!(
            "| {name} | {} | {} to {} |",
            shown(middle(of)),
            shown(least),
            shown(most)
        );
        for one in of {
            let _ = write!(line, " {} |", shown(*one));
        }
        line + "\n"
    };
    let ids: Vec<&str> = runs.iter().map(|(id, _)| id.as_str()).collect();
    let mut out = format!(
        "| step | the middle run | least to most | {} |\n|---|---:|---:|{}\n",
        ids.join(" | "),
        "---:|".repeat(ids.len())
    );
    let mut rows: Vec<(&str, Vec<f64>)> = STEPS
        .iter()
        .enumerate()
        .map(|(i, name)| (*name, runs.iter().map(|(_, s)| s[i]).collect()))
        .collect();
    rows.sort_by(|a, b| middle(&b.1).total_cmp(&middle(&a.1)));
    for (name, of) in &rows {
        out += &row(name, of);
    }
    let whole: Vec<f64> = runs.iter().map(|(_, s)| s.iter().sum()).collect();
    out += &row("the whole", &whole);
    out
}

// `measure standard-change <root> <since, or ""> <tasks, or "">`, or `measure standard-change task`, the text of [`TASK`].
pub fn cli(args: &[String], projects: &Path) -> Reply {
    if args == ["task"] {
        return super::reply(TASK.to_owned(), String::new(), 0);
    }
    let [root, since, tasks] = args else {
        return super::reply(String::new(), USAGE.to_owned(), 2);
    };
    let (Some(since), Some(common)) = (
        iso::parse(since).or(since.is_empty().then_some(0.0)),
        karo_text::layout::common_dir(Path::new(root)),
    ) else {
        return super::reply(String::new(), USAGE.to_owned(), 2);
    };
    let ids: Vec<String> = if tasks.is_empty() {
        let listed = git(
            Path::new(root),
            &[
                "grep",
                "-l",
                FIELD,
                "staging",
                "--",
                "specs/*/standalone-tasks/*.md",
            ],
        );
        let names = listed.lines().filter_map(|l| l.rsplit('/').next());
        names
            .map(|n| n.trim_end_matches(".md").to_owned())
            .collect()
    } else {
        tasks.split_whitespace().map(str::to_owned).collect()
    };
    let log = records_of(&common.join("builder-pool.log"));
    let (mut runs, mut left) = (Vec::new(), Vec::new());
    for id in ids {
        match run(projects, &log, &id) {
            Some((from, steps)) if from >= since => runs.push((id, steps)),
            Some(_) => {}
            None => left.push(id),
        }
    }
    let mut out = format!("{} finished run(s)", runs.len());
    if !left.is_empty() {
        let _ = write!(
            out,
            "; not finished, or its transcript gone: {}",
            left.join(" ")
        );
    }
    out += "\n";
    if !runs.is_empty() {
        out += &table(&runs);
    }
    super::reply(out, String::new(), 0)
}

#[cfg(test)]
mod tests;
