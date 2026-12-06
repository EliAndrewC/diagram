//! A fix-up builder's make runs from its transcript, and each run's steps from its `Phase` lines (468 T264): the readers behind
//! [`super::report`], the method in the parent's header.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use l7r_shared::checks::arbiter::epoch_iso;
use serde_json::Value;

/// The latest a headless launch's first transcript line comes after its dispatch line and is still read as its own, in seconds: the
/// four of 2026-12-06 came 2.1 to 5.4 s after theirs.
const LAUNCH_S: f64 = 300.0;

/// The steps that end a crate-checks run's `lint --fix`: its first build, test or cover line.
const HEAVY: [&str; 4] = ["build", "test", "cover-build", "cover-run"];

/// One make run: its span (no end where its background task's notification never came), its targets, its `CRATE=` set, how it ended.
#[derive(Debug, Clone, PartialEq)]
pub struct Run {
    pub start: f64,
    pub end: Option<f64>,
    pub targets: String,
    pub crates: Vec<String>,
    pub how: String,
    pub killed: bool,
}

/// The JSON lines of `text`, others skipped.
#[must_use]
pub fn lines(text: &str) -> Vec<Value> {
    text.lines()
        .filter_map(|l| serde_json::from_str::<Value>(l).ok())
        .collect()
}

/// A record's `timestamp` as epoch seconds, None where it has none.
fn at(v: &Value) -> Option<f64> {
    v["timestamp"].as_str().map(epoch_iso).filter(|t| *t > 0.0)
}

/// The project directory Claude Code keeps a tree's transcripts in: each `/` and `.` of the tree's path a `-`.
#[must_use]
pub fn project_dir(projects: &Path, tree: &str) -> PathBuf {
    projects.join(tree.replace(['/', '.'], "-"))
}

/// The transcript of the builder dispatched into `tree` at `dispatched`: the `*.jsonl` of its project directory whose first stamp is
/// the earliest within [dispatched, dispatched + `LAUNCH_S`].
#[must_use]
pub fn find(projects: &Path, tree: &str, dispatched: f64) -> Option<PathBuf> {
    let dir = project_dir(projects, tree);
    let mut best: Option<(f64, PathBuf)> = None;
    for entry in std::fs::read_dir(&dir).ok()?.flatten() {
        let path = entry.path();
        if path.extension().is_none_or(|e| e != "jsonl") {
            continue;
        }
        let text = std::fs::read_to_string(&path).unwrap_or_default();
        let Some(first) = text
            .lines()
            .filter_map(|l| serde_json::from_str::<Value>(l).ok())
            .find_map(|v| at(&v))
        else {
            continue;
        };
        if first >= dispatched
            && first <= dispatched + LAUNCH_S
            && best.as_ref().is_none_or(|(t, _)| first < *t)
        {
            best = Some((first, path));
        }
    }
    best.map(|(_, p)| p)
}

/// A tool result's text: its content when a string, else its first text part's.
fn result_text(c: &Value) -> &str {
    c["content"].as_str().unwrap_or_else(|| {
        c["content"]
            .as_array()
            .and_then(|a| a.iter().find_map(|p| p["text"].as_str()))
            .unwrap_or_default()
    })
}

/// The text between `<tag>` and `</tag>` in `text`.
fn tag<'a>(text: &'a str, tag: &str) -> Option<&'a str> {
    let open = format!("<{tag}>");
    let from = text.find(&open)? + open.len();
    let to = text[from..].find(&format!("</{tag}>"))?;
    Some(&text[from..from + to])
}

/// The `CRATE=` set of a command, sorted (`CRATE="a b"`, `CRATE='a'` or `CRATE=a`).
#[must_use]
pub fn crates(cmd: &str) -> Vec<String> {
    let Some(i) = cmd.find("CRATE=") else {
        return Vec::new();
    };
    let rest = &cmd[i + "CRATE=".len()..];
    let value = match rest.chars().next() {
        Some(q @ ('"' | '\'')) => rest[1..].split(q).next().unwrap_or_default(),
        _ => rest.split_whitespace().next().unwrap_or_default(),
    };
    let set: BTreeSet<String> = value.split_whitespace().map(str::to_owned).collect();
    set.into_iter().collect()
}

/// What a tool call's result said: its stamp, whether an error, whether a hook blocked it, its background task's id and whether the
/// harness moved it there at its timeout.
struct Said {
    at: f64,
    error: bool,
    blocked: bool,
    background: bool,
    moved: bool,
}

/// The results of a transcript's tool calls by tool-use id.
fn results(rows: &[Value]) -> BTreeMap<String, Said> {
    let mut out = BTreeMap::new();
    for r in rows.iter().filter(|r| r["type"] == "user") {
        let Some(t) = at(r) else { continue };
        for c in r["message"]["content"].as_array().into_iter().flatten() {
            let Some(id) = c["tool_use_id"].as_str() else {
                continue;
            };
            let error = c["is_error"] == true;
            let extra = &r["toolUseResult"];
            out.insert(
                id.to_owned(),
                Said {
                    at: t,
                    error,
                    blocked: error && result_text(c).starts_with("PreToolUse:"),
                    background: extra["backgroundTaskId"].is_string(),
                    moved: !extra["timedOutAfterMs"].is_null(),
                },
            );
        }
    }
    out
}

/// Each background task's first notification by its tool-use id: its stamp and `<status>`.
fn notices(rows: &[Value]) -> BTreeMap<String, (f64, String)> {
    let mut out = BTreeMap::new();
    for r in rows
        .iter()
        .filter(|r| r["type"] == "queue-operation" && r["operation"] == "enqueue")
    {
        let text = r["content"].as_str().unwrap_or_default();
        if let (Some(t), Some(id)) = (at(r), tag(text, "tool-use-id")) {
            let status = tag(text, "status").unwrap_or("?").to_owned();
            out.entry(id.to_owned()).or_insert((t, status));
        }
    }
    out
}

/// The make runs of a transcript in order, and the count of make calls a hook blocked (which ran nothing).
#[must_use]
pub fn runs(rows: &[Value]) -> (Vec<Run>, usize) {
    let said = results(rows);
    let notes = notices(rows);
    let (mut out, mut blocked) = (Vec::new(), 0);
    for r in rows.iter().filter(|r| r["type"] == "assistant") {
        let Some(t) = at(r) else { continue };
        for c in r["message"]["content"].as_array().into_iter().flatten() {
            let cmd = c["input"]["command"].as_str().unwrap_or_default();
            let made = l7r_shared::make::invoked(cmd);
            if c["type"] != "tool_use" || c["name"] != "Bash" || made.is_empty() {
                continue;
            }
            let id = c["id"].as_str().unwrap_or_default();
            let Some(s) = said.get(id) else { continue };
            if s.blocked {
                blocked += 1;
                continue;
            }
            let mut targets: Vec<String> = Vec::new();
            for m in made {
                if !targets.contains(&m) {
                    targets.push(m);
                }
            }
            let (end, how, killed) = if s.background {
                let lead = if s.moved {
                    "moved at its timeout"
                } else {
                    "background"
                };
                notes.get(id).map_or_else(
                    || (None, format!("{lead}, no end seen"), false),
                    |(e, st)| (Some(*e), format!("{lead}, {st}"), st == "killed"),
                )
            } else {
                let how = if s.error { "error" } else { "done" };
                (Some(s.at), how.to_owned(), false)
            };
            out.push(Run {
                start: t,
                end,
                targets: targets.join("+"),
                crates: crates(cmd),
                how,
                killed,
            });
        }
    }
    (out, blocked)
}

/// One `Phase` line: its step, span, first crate and make target.
#[derive(Debug, Clone, PartialEq)]
pub struct Phase {
    pub step: String,
    pub t0: f64,
    pub t1: f64,
    pub krate: String,
    pub make: String,
}

/// The `Phase` lines of each of `sids` in the `*.jsonl` files of `events` changed at or after `since`, each sorted by its start.
#[must_use]
pub fn phases(events: &Path, sids: &[String], since: f64) -> BTreeMap<String, Vec<Phase>> {
    let mut out: BTreeMap<String, Vec<Phase>> = BTreeMap::new();
    let Ok(dir) = std::fs::read_dir(events) else {
        return out;
    };
    for entry in dir.flatten() {
        let path = entry.path();
        let fresh = entry
            .metadata()
            .and_then(|m| m.modified())
            .ok()
            .and_then(|m| m.duration_since(std::time::UNIX_EPOCH).ok())
            .is_some_and(|d| d.as_secs_f64() >= since);
        if path.extension().is_none_or(|e| e != "jsonl") || !fresh {
            continue;
        }
        let text = std::fs::read_to_string(&path).unwrap_or_default();
        for line in text.lines().filter(|l| l.contains("\"Phase\"")) {
            let Some(sid) = sids.iter().find(|s| line.contains(s.as_str())) else {
                continue;
            };
            let Ok(v) = serde_json::from_str::<Value>(line) else {
                continue;
            };
            if v["ev"] != "Phase" || v["sid"] != sid.as_str() {
                continue;
            }
            let t = |k: &str| epoch_iso(v[k].as_str().unwrap_or_default());
            out.entry(sid.clone()).or_default().push(Phase {
                step: v["step"].as_str().unwrap_or_default().to_owned(),
                t0: t("t0"),
                t1: t("t1"),
                krate: v["crates"][0].as_str().unwrap_or_default().to_owned(),
                make: v["make"].as_str().unwrap_or_default().to_owned(),
            });
        }
    }
    for v in out.values_mut() {
        v.sort_by(|a, b| a.t0.total_cmp(&b.t0));
    }
    out
}

/// The length of the union of `spans`, in seconds.
#[must_use]
pub fn union(mut spans: Vec<(f64, f64)>) -> f64 {
    spans.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut total = 0.0;
    let mut open: Option<(f64, f64)> = None;
    for (a, b) in spans {
        match open {
            Some((s, e)) if a <= e => open = Some((s, e.max(b))),
            _ => {
                if let Some((s, e)) = open {
                    total += e - s;
                }
                open = Some((a, b));
            }
        }
    }
    total + open.map_or(0.0, |(s, e)| e - s)
}

/// A run's steps in seconds: `lint --fix` whole and by crate, then wait, build, test, cover-build and cover-run (each the union of
/// its lines' spans), those with no line left out.
#[derive(Debug, Default, PartialEq)]
pub struct Steps {
    pub lint: Option<(f64, Vec<(String, f64)>)>,
    pub parts: Vec<(&'static str, f64)>,
}

/// The steps of `run` from its builder's `Phase` lines: those of its own make targets starting inside its span (no end: the last such
/// line's end), so a run beside it in the background lends it none.
#[must_use]
pub fn steps(run: &Run, all: &[Phase]) -> Steps {
    let (start, end) = (run.start, run.end);
    let inside: Vec<&Phase> = all
        .iter()
        .filter(|p| run.targets.split('+').any(|t| t == p.make))
        .filter(|p| p.t0 >= start && end.is_none_or(|e| p.t0 <= e))
        .collect();
    let stop = end.unwrap_or_else(|| inside.iter().map(|p| p.t1).fold(start, f64::max));
    let heavy = inside
        .iter()
        .filter(|p| HEAVY.contains(&p.step.as_str()))
        .map(|p| p.t0)
        .reduce(f64::min);
    let small: Vec<&&Phase> = inside
        .iter()
        .filter(|p| p.step == "slot-small" && heavy.is_none_or(|h| p.t0 < h))
        .collect();
    let lint = small.first().map(|first| {
        let lint_end = heavy.unwrap_or(stop);
        let mut by: Vec<(String, f64)> = Vec::new();
        let mut marks: Vec<(&str, f64)> = Vec::new();
        for p in &small {
            if marks.last().is_none_or(|(k, _)| *k != p.krate) {
                marks.push((&p.krate, p.t0));
            }
        }
        for (i, (k, t)) in marks.iter().enumerate() {
            let next = marks.get(i + 1).map_or(lint_end, |m| m.1);
            match by.iter_mut().find(|(have, _)| have == k) {
                Some(slot) => slot.1 += next - t,
                None => by.push(((*k).to_owned(), next - t)),
            }
        }
        (lint_end - first.t0, by)
    });
    let mut parts = Vec::new();
    for (name, kinds) in [
        ("wait", &["slot-wait", "tool-build"][..]),
        ("build", &["build"][..]),
        ("test", &["test"][..]),
        ("cover-build", &["cover-build"][..]),
        ("cover-run", &["cover-run"][..]),
    ] {
        let spans: Vec<(f64, f64)> = inside
            .iter()
            .filter(|p| kinds.contains(&p.step.as_str()))
            .map(|p| (p.t0, p.t1))
            .collect();
        if !spans.is_empty() {
            parts.push((name, union(spans)));
        }
    }
    Steps { lint, parts }
}
