//! `l7r-gate measure tree-idle` - each builder tree's busy and idle minutes over a window, the idle classed by what the coordinating
//! session was doing, and the HELD pass (472 T16, promoting `docs/records/measurements/2026-11-27/tree-idle/tree-idle.py` as 472 T04 changed
//! it in a scratch copy; the method: `docs/records/measurements/2026-11-27/tree-idle/results-2026-12-01.md`): `make tree-idle`.
//!
//! WHY: 472 T04 ran the script twice as a changed scratch copy; a repeat analysis is a `measure` subcommand, never another copy.
//!
//! THE METHOD. A builder is an `Agent` dispatch of the session's transcript (`--transcript`, its file stem the session id) whose
//! prompt names a tree - its brief's `TREE=<path>`, else a `.clones/diagram-backlog-<t|b><n>` or `.worktrees/<t|b><n>` path - mapped
//! to the `agentId` its tool result names. Every feature's event log (`*.jsonl` of `--events`, or `l7r-events/` of `--common`) is
//! read: on 2026-12-01 the builders' `SubagentStart` and `SubagentStop` lines sat in 15 logs. A builder is busy from its first start
//! to its last stop; one with no `SubagentStop` ends at its last logged event (`aid` or `by`), never at the window's end (464 T148's
//! unstopped builder held t270 busy a whole window); each is clipped to the window, and one wholly outside it is dropped (a builder
//! starting past the window's end counted negative busy). A tree is busy while any builder of its is, idle otherwise; each idle 10 s
//! is classed: `a landing running` (a `make land` `Phase` span, spans under 90 s apart joined), else `session stopped, its turn ended`
//! (the session's last `Stop` or `UserPromptSubmit` before it a `Stop`), else `session in its own turn`.
//!
//! THE HELD PASS: each warm tree's (`--warm`, a comma list; every tree when not given) idle 10 s by how many of all the trees were
//! busy then, and with `--warm` whether a tree outside the warm ones was busy beside it.

use std::collections::{BTreeMap, HashMap};
use std::fmt::Write as _;
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

use fancy_regex::Regex;
use l7r_gate_core::record::args::{parse, Spec};
use l7r_shared::checks::arbiter::epoch_iso;
use serde_json::Value;

use super::events::re;
use super::reply;
use crate::Reply;

const USAGE: &str = "usage: l7r-gate measure tree-idle --transcript <session.jsonl> (--common <git common dir> | --events <dir>) --from ISO --to ISO [--min-gap MIN] [--warm TREE,...]\n";

/// The step each idle stretch is classed by, as the script sampled it.
const STEP: f64 = 10.0;
/// Two landing spans this close (seconds) are one run.
const JOIN: f64 = 90.0;
/// The classes, in the order printed.
const CLASSES: [&str; 3] = [
    "session in its own turn",
    "a landing running",
    "session stopped, its turn ended",
];

static TREE_MARK: LazyLock<Regex> = LazyLock::new(|| re(r"(?m)^BUILDER-BRIEF .*\bTREE=(\S+)"));
static TREE_PATH: LazyLock<Regex> =
    LazyLock::new(|| re(r"/\.(?:clones|worktrees)/(diagram-backlog-[tb]\d+|[tb]\d+)\b"));
static AGENT_ID: LazyLock<Regex> = LazyLock::new(|| re(r"agentId: (a[0-9a-f]{12,})"));

fn usage(why: &str) -> Reply {
    reply(
        String::new(),
        format!("{USAGE}l7r-gate measure tree-idle: error: {why}\n"),
        2,
    )
}

/// The tree a builder's prompt names: its brief's `TREE=` path's last part, else a pool tree's path.
fn tree_of(prompt: &str) -> Option<String> {
    if let Ok(Some(c)) = TREE_MARK.captures(prompt) {
        let path = c.get(1).map_or("", |m| m.as_str()).trim_end_matches('/');
        return Some(path.rsplit('/').next().unwrap_or(path).to_owned());
    }
    TREE_PATH
        .captures(prompt)
        .ok()
        .flatten()
        .and_then(|c| c.get(1).map(|m| m.as_str().to_owned()))
}

/// Each builder's agent id to its tree, from the session's transcript.
fn builders(transcript: impl BufRead) -> HashMap<String, String> {
    let mut asked: HashMap<String, String> = HashMap::new();
    let mut out = HashMap::new();
    for line in transcript.split(b'\n').map_while(Result::ok) {
        let has = |n: &[u8]| memchr::memmem::find(&line, n).is_some();
        if !has(b"\"Agent\"") && !has(b"agentId") {
            continue;
        }
        let Ok(row) = serde_json::from_slice::<Value>(&line) else {
            continue;
        };
        let Some(blocks) = row["message"]["content"].as_array() else {
            continue;
        };
        for b in blocks {
            if b["type"] == "tool_use" && b["name"] == "Agent" {
                if let (Some(tree), Some(id)) = (
                    tree_of(b["input"]["prompt"].as_str().unwrap_or_default()),
                    b["id"].as_str(),
                ) {
                    asked.insert(id.to_owned(), tree);
                }
            } else if b["type"] == "tool_result" {
                let Some(tree) = b["tool_use_id"].as_str().and_then(|id| asked.get(id)) else {
                    continue;
                };
                let text = b["content"].to_string();
                if let Ok(Some(c)) = AGENT_ID.captures(&text) {
                    out.insert(c.get(1).map_or("", |m| m.as_str()).to_owned(), tree.clone());
                }
            }
        }
    }
    out
}

/// What the event logs say: each builder's starts, stops and last event; the landing spans; the session's prompts and stops.
#[derive(Default)]
struct Logged {
    starts: HashMap<String, Vec<f64>>,
    stops: HashMap<String, Vec<f64>>,
    last: HashMap<String, f64>,
    lands: Vec<(f64, f64)>,
    /// The session's `UserPromptSubmit` (false) and `Stop` (true) lines, by time.
    marks: Vec<(f64, bool)>,
}

fn at(v: &Value) -> Option<f64> {
    v.as_str().map(epoch_iso).filter(|t| *t > 0.0)
}

/// Whether a log line can matter: a landing's `Phase` line, or one naming an agent or a session's prompt or stop (the logs held
/// 206 MB on 2026-12-03; a line none of these names is never parsed).
fn wanted(line: &[u8]) -> bool {
    let has = |n: &[u8]| memchr::memmem::find(line, n).is_some();
    if has(b"\"Phase\"") {
        return has(b"\"make\":\"land\"");
    }
    has(b"\"aid\"") || has(b"\"by\"") || has(b"UserPromptSubmit") || has(b"\"Stop\"")
}

/// Every event log's lines that matter, read a line at a time (the logs whole held 885 MB at once on the first real run).
fn read_logs(logs: &[PathBuf], agents: &HashMap<String, String>, session: &str) -> Logged {
    let mut l = Logged::default();
    let lines = logs
        .iter()
        .filter_map(|f| std::fs::File::open(f).ok())
        .flat_map(|f| BufReader::new(f).split(b'\n').map_while(Result::ok));
    for line in lines {
        if !wanted(&line) {
            continue;
        }
        let Ok(e) = serde_json::from_slice::<Value>(&line) else {
            continue;
        };
        let ev = e["ev"].as_str().unwrap_or_default();
        if ev == "Phase" {
            if let (true, Some(a), Some(b)) = (e["make"] == "land", at(&e["t0"]), at(&e["t1"])) {
                l.lands.push((a, b));
            }
            continue;
        }
        let Some(t) = at(&e["t"]) else { continue };
        let aid = e["aid"].as_str().filter(|a| agents.contains_key(*a));
        if let Some(who) = e["by"]
            .as_str()
            .or(e["aid"].as_str())
            .filter(|a| agents.contains_key(*a))
        {
            let last = l.last.entry(who.to_owned()).or_insert(t);
            *last = last.max(t);
        }
        match (ev, aid) {
            ("SubagentStart", Some(a)) => l.starts.entry(a.to_owned()).or_default().push(t),
            ("SubagentStop", Some(a)) => l.stops.entry(a.to_owned()).or_default().push(t),
            ("UserPromptSubmit" | "Stop", _) if e["sid"] == session => {
                l.marks.push((t, ev == "Stop"));
            }
            _ => {}
        }
    }
    l.marks.sort_by(|x, y| x.0.total_cmp(&y.0));
    l.lands.sort_by(|x, y| x.0.total_cmp(&y.0));
    l
}

/// Spans merged where they overlap or touch (`gap` seconds apart for the landing runs).
fn merged(mut spans: Vec<(f64, f64)>, gap: f64) -> Vec<(f64, f64)> {
    spans.sort_by(|x, y| x.0.total_cmp(&y.0));
    let mut out: Vec<(f64, f64)> = Vec::new();
    for (a, b) in spans {
        match out.last_mut() {
            Some(last) if a - last.1 <= gap => last.1 = last.1.max(b),
            _ => out.push((a, b)),
        }
    }
    out
}

fn inside(spans: &[(f64, f64)], t: f64) -> bool {
    spans.iter().any(|(a, b)| *a <= t && t < *b)
}

/// An epoch second's `HH:MM` and its ISO stamp.
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "a window's epoch second, positive"
)]
fn civil(t: f64) -> (String, String) {
    let (year, month, day, hour, min, sec) = l7r_shared::log::civil(t as u64);
    (
        format!("{hour:02}:{min:02}"),
        format!("{year:04}-{month:02}-{day:02}T{hour:02}:{min:02}:{sec:02}Z"),
    )
}

fn classes(by: &[f64; 3], places: usize) -> String {
    CLASSES
        .iter()
        .zip(by)
        .filter(|(_, v)| **v > 0.0)
        .map(|(k, v)| format!("{k} {v:.places$}"))
        .collect::<Vec<_>>()
        .join(", ")
}

struct Ask {
    window: (f64, f64),
    min_gap: f64,
    warm: Option<Vec<String>>,
}

fn report(agents: &HashMap<String, String>, l: &Logged, ask: &Ask) -> String {
    let (w0, w1) = ask.window;
    let mut busy: BTreeMap<&str, Vec<(f64, f64)>> = BTreeMap::new();
    for (a, starts) in &l.starts {
        let s = starts.iter().copied().fold(f64::INFINITY, f64::min);
        let ended = || w1.min(l.last.get(a).copied().unwrap_or(s));
        let e = l.stops.get(a).map_or_else(ended, |v| {
            v.iter().copied().fold(f64::NEG_INFINITY, f64::max)
        });
        let e = if e < s { ended() } else { e };
        if s >= w1 || e <= w0 {
            continue;
        }
        busy.entry(agents[a].as_str())
            .or_default()
            .push((s.max(w0), e.min(w1)));
    }
    let busy: BTreeMap<&str, Vec<(f64, f64)>> =
        busy.into_iter().map(|(t, v)| (t, merged(v, 0.0))).collect();
    let runs = merged(
        l.lands
            .iter()
            .filter(|s| s.1 > w0 && s.0 < w1)
            .map(|s| (s.0.max(w0), s.1.min(w1)))
            .collect(),
        JOIN,
    );
    let stopped = |t: f64| {
        let i = l.marks.partition_point(|m| m.0 <= t);
        i > 0 && l.marks[i - 1].1
    };
    let class = |t: f64| {
        if inside(&runs, t) {
            1
        } else if stopped(t) {
            2
        } else {
            0
        }
    };
    let minutes = (w1 - w0) / 60.0;
    let mut out = format!(
        "tree-idle {} to {}: builders mapped to a tree {}\n",
        civil(w0).1,
        civil(w1).1,
        agents.len()
    );
    let mut total = [0.0; 3];
    let mut rows = Vec::new();
    for (tree, spans) in &busy {
        let on: f64 = spans.iter().map(|(a, b)| b - a).sum::<f64>() / 60.0;
        let _ = writeln!(out, "{tree} busy {on:.0} min of {minutes:.0}");
        let mut cur = w0;
        let mut gaps = Vec::new();
        for (a, b) in spans {
            if *a > cur {
                gaps.push((cur, *a));
            }
            cur = cur.max(*b);
        }
        if cur < w1 {
            gaps.push((cur, w1));
        }
        for (a, b) in gaps {
            let mut by = [0.0; 3];
            let mut t = a;
            while t < b {
                by[class(t)] += (b - t).min(STEP) / 60.0;
                t += STEP;
            }
            for (k, v) in total.iter_mut().zip(by) {
                *k += v;
            }
            rows.push((a, *tree, (b - a) / 60.0, by));
        }
    }
    rows.sort_by(|x, y| x.0.total_cmp(&y.0).then(x.1.cmp(y.1)));
    let _ = writeln!(out, "gaps of {} min or more:", ask.min_gap);
    for (a, tree, len, by) in rows.iter().filter(|r| r.2 >= ask.min_gap) {
        let _ = writeln!(
            out,
            "  {} {tree} idle {len:.1}: {}",
            civil(*a).0,
            classes(by, 1)
        );
    }
    let _ = writeln!(
        out,
        "tree-idle minutes by what the session was doing: {}; total {:.0}",
        classes(&total, 0),
        total.iter().sum::<f64>()
    );
    let _ = writeln!(
        out,
        "landing runs: {:.0} min, {} runs",
        runs.iter().fold(0.0, |sum, (a, b)| sum + b - a) / 60.0,
        runs.len()
    );
    out.push_str(&held(&busy, ask, &|t| usize::from(stopped(t)) * 2));
    out
}

/// The HELD pass: each warm tree's idle 10 s by how many of all the trees were busy, its class the session's turn or its stop.
fn held(busy: &BTreeMap<&str, Vec<(f64, f64)>>, ask: &Ask, class: &dyn Fn(f64) -> usize) -> String {
    let (w0, w1) = ask.window;
    let warm: Vec<&str> = ask.warm.as_ref().map_or_else(
        || busy.keys().copied().collect(),
        |w| w.iter().map(String::as_str).collect(),
    );
    let none = Vec::new();
    let is_busy = |tree: &str, t: f64| inside(busy.get(tree).unwrap_or(&none), t);
    let mut by: BTreeMap<usize, [f64; 3]> = BTreeMap::new();
    let mut beside = [0.0; 2];
    let mut t = w0;
    while t < w1 {
        let n = busy.keys().filter(|tree| is_busy(tree, t)).count();
        let outside = busy
            .keys()
            .any(|tree| !warm.contains(tree) && is_busy(tree, t));
        for tree in &warm {
            if !is_busy(tree, t) {
                by.entry(n).or_insert([0.0; 3])[class(t)] += STEP / 60.0;
                beside[usize::from(!outside)] += STEP / 60.0;
            }
        }
        t += STEP;
    }
    let mut out =
        "held (each warm tree's idle minutes by how many trees were busy then):\n".to_owned();
    for (n, v) in &by {
        let _ = writeln!(out, "  {n} busy: {}", classes(v, 1));
    }
    if ask.warm.is_some() {
        let _ = writeln!(
            out,
            "  a tree outside the warm ones busy {:.1}, none {:.1}",
            beside[0], beside[1]
        );
    }
    out
}

/// The files of a directory ending `.jsonl`, sorted.
fn logs(dir: &Path) -> Vec<PathBuf> {
    let mut out: Vec<PathBuf> = std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.is_file() && p.extension().is_some_and(|e| e == "jsonl"))
        .collect();
    out.sort();
    out
}

/// `l7r-gate measure tree-idle ...`.
#[must_use]
pub fn cli(args: &[String]) -> Reply {
    let p = match parse(
        args,
        &[
            Spec::value("--transcript"),
            Spec::value("--common"),
            Spec::value("--events"),
            Spec::value("--from"),
            Spec::value("--to"),
            Spec::value("--min-gap"),
            Spec::value("--warm"),
        ],
    ) {
        Ok(p) => p,
        Err(why) => return usage(&why),
    };
    let window = (
        epoch_iso(p.text("--from", "")),
        epoch_iso(p.text("--to", "")),
    );
    if window.0 <= 0.0 || window.1 <= window.0 {
        return usage("--from and --to take ISO UTC stamps, --from the earlier");
    }
    let Ok(min_gap) = p.text("--min-gap", "3").parse::<f64>() else {
        return usage("--min-gap takes minutes");
    };
    let transcript = Path::new(p.text("--transcript", ""));
    if !p.has("--transcript") {
        return usage("--transcript <the coordinating session's transcript> is required");
    }
    let file = match std::fs::File::open(transcript) {
        Ok(f) => f,
        Err(e) => return usage(&format!("{}: {e}", transcript.display())),
    };
    let session = transcript
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or_default();
    let events = if p.has("--events") {
        PathBuf::from(p.text("--events", ""))
    } else {
        Path::new(p.text("--common", "")).join("l7r-events")
    };
    let texts = logs(&events);
    if texts.is_empty() {
        return usage(&format!(
            "no event logs under {} (give --common or --events)",
            events.display()
        ));
    }
    let agents = builders(BufReader::new(file));
    let logged = read_logs(&texts, &agents, session);
    let warm = p
        .has("--warm")
        .then(|| p.text("--warm", "").split(',').map(str::to_owned).collect());
    reply(
        report(
            &agents,
            &logged,
            &Ask {
                window,
                min_gap,
                warm,
            },
        ),
        String::new(),
        0,
    )
}

#[cfg(test)]
mod tests;
