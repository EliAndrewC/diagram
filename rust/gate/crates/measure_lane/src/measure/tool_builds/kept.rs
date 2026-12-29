// The kept-build runs a builder saw: each tool result of a transcript carrying the line the launcher prints when it runs a kept build,
// the tree's own commit's or an older one's
// (`KARO_GATE_KEPT` in `scripts/gates/karo-gate.sh`), stamped inside the window, with its task (the transcript's first
// `BUILDER-BRIEF <feature> <tasks>`) and the make its call ran. It is counted once by (stamp, rule, transcript), since a result can
// repeat the line under a refusal. An EPISODE is one task, one rule and one kept build: each would have cost at least one build.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::time::{Duration, UNIX_EPOCH};

use fancy_regex::Regex;
use karo_check_rounds::checks::arbiter::epoch_iso;
use serde_json::Value;

// The line of a kept build that lacks the edits of crates the command only builds on; one of an older commit names it before the comma (499 T78).
const LINE: &str = r"karo-gate: (?:karo-rust is|this command runs) develop's kept build, ([0-9a-f]{10})(?: \(of an older commit [^)]*\))?, without this tree's edits of [^;]*?(?:; KARO_GATE_OWN_BUILD=1 builds and runs the tree's own)? \(489 (T6[56])\)";
// The line of a build that lacks the tree's edits of the tool's own code too (`tools_kept_any`, the GM's ruling of 2026-12-23), whatever tool.
const ANY: &str = r"karo-(?:gate|guard): (?:karo-(?:gate|rust) is )?a kept build, ([0-9a-f]{10}), (without what) this tree or its base changes";
const BRIEF: &str = r"BUILDER-BRIEF (\d+|standalone) ([ST]\d+[a-z]?(?:[,+ ][ST]\d+[a-z]?)*)";
const MAKE: &str = r"make (?:-C \S+ )?([a-z][\w-]*)";
// A transcript holds no run where its text lacks this.
const MARKS: [&str; 2] = ["develop's kept build", "a kept build, "];

// One run: its stamp, the task (none where no brief), the rule as the line names it (`T65` a paperwork command's, `T66` `karo-rust`'s, `any` the rest), the
// kept build, the make and its transcript's name.
#[derive(Clone, Debug, PartialEq)]
pub struct Run {
    pub t: String,
    pub task: Option<String>,
    pub rule: String,
    pub sha: String,
    pub make: String,
    pub file: String,
}

fn re(pattern: &str) -> Regex {
    karo_text::regex::build(pattern).unwrap_or_else(|_| unreachable!("a fixed pattern compiles"))
}

// The content blocks of a transcript line's message, a plain text made one block.
fn blocks(d: &Value) -> Vec<Value> {
    match &d["message"]["content"] {
        Value::String(s) => vec![serde_json::json!({"type": "text", "text": s})],
        Value::Array(a) => a.clone(),
        _ => Vec::new(),
    }
}

// A tool result's text, its blocks joined.
fn body(c: &Value) -> String {
    match &c["content"] {
        Value::String(s) => s.clone(),
        Value::Array(a) => a
            .iter()
            .filter_map(|x| x["text"].as_str())
            .collect::<Vec<_>>()
            .join(" "),
        _ => String::new(),
    }
}

// The runs of one transcript (`file` its name, `text` its lines) stamped within `[lo, hi]`.
#[must_use]
pub fn runs(file: &str, text: &str, (lo, hi): (f64, f64)) -> Vec<Run> {
    let (lines, brief, make) = ([re(LINE), re(ANY)], re(BRIEF), re(MAKE));
    let (mut task, mut calls, mut out, mut seen) =
        (None, HashMap::new(), Vec::new(), BTreeSet::new());
    for l in text.lines() {
        let Ok(d) = serde_json::from_str::<Value>(l) else {
            continue;
        };
        let stamp = d["timestamp"].as_str().unwrap_or_default();
        for c in blocks(&d) {
            match c["type"].as_str() {
                Some("text") if task.is_none() => {
                    if let Ok(Some(m)) = brief.captures(c["text"].as_str().unwrap_or_default()) {
                        task = Some(format!("{} {}", &m[1], &m[2]));
                    }
                }
                Some("tool_use") => {
                    let cmd = c["input"]["command"]
                        .as_str()
                        .unwrap_or_default()
                        .to_owned();
                    calls.insert(c["id"].as_str().unwrap_or_default().to_owned(), cmd);
                }
                Some("tool_result") => {
                    let at = epoch_iso(stamp);
                    let text = body(&c);
                    let found = lines
                        .iter()
                        .flat_map(|l| l.captures_iter(&text).map_while(Result::ok));
                    for m in found {
                        let rule = if m[2].starts_with('T') { &m[2] } else { "any" }.to_owned();
                        if !(lo <= at && at <= hi && seen.insert((stamp.to_owned(), rule.clone())))
                        {
                            continue;
                        }
                        let cmd = calls
                            .get(c["tool_use_id"].as_str().unwrap_or_default())
                            .map_or("", String::as_str);
                        let mk = make
                            .captures(cmd)
                            .ok()
                            .flatten()
                            .map_or("?".to_owned(), |k| k[1].to_owned());
                        out.push(Run {
                            t: stamp.to_owned(),
                            task: task.clone(),
                            rule,
                            sha: m[1].to_owned(),
                            make: mk,
                            file: file.to_owned(),
                        });
                    }
                }
                _ => {}
            }
        }
    }
    out
}

// Every `*.jsonl` under `dir`, at any depth, changed since `since` (epoch seconds).
#[must_use]
pub fn transcripts(dir: &Path, since: f64) -> Vec<PathBuf> {
    let floor = UNIX_EPOCH + Duration::from_secs_f64(since.max(0.0));
    let (mut out, mut todo) = (Vec::new(), vec![dir.to_path_buf()]);
    while let Some(d) = todo.pop() {
        for e in std::fs::read_dir(&d).into_iter().flatten().flatten() {
            // a file gone since the listing has no metadata, and is passed by
            let (p, meta) = (e.path(), e.metadata().ok());
            if meta.as_ref().is_some_and(std::fs::Metadata::is_dir) {
                todo.push(p);
            } else if p.extension().is_some_and(|x| x == "jsonl")
                && meta
                    .and_then(|m| m.modified().ok())
                    .is_some_and(|t| t >= floor)
            {
                out.push(p);
            }
        }
    }
    out.sort();
    out
}

// The runs of every transcript under `dir` changed since the window began.
#[must_use]
pub fn read(dir: &Path, window: (f64, f64)) -> Vec<Run> {
    let mut out = Vec::new();
    for p in transcripts(dir, window.0) {
        let text = std::fs::read_to_string(&p).unwrap_or_default();
        if MARKS.iter().any(|m| text.contains(m)) {
            let name = p
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_default();
            out.extend(runs(&name, &text, window));
        }
    }
    out
}

// The runs counted: in all, by rule and make, the episodes by rule, and by task.
#[must_use]
pub fn table(runs: &[Run]) -> String {
    let mut out = format!(
        "{} tool results carrying the kept build's line in the window\n",
        runs.len()
    );
    let mut by: BTreeMap<(&str, &str), usize> = BTreeMap::new();
    let mut tasks: BTreeMap<&str, usize> = BTreeMap::new();
    let mut episodes: BTreeSet<(Option<&str>, &str, &str)> = BTreeSet::new();
    for r in runs {
        *by.entry((&r.rule, &r.make)).or_default() += 1;
        *tasks
            .entry(r.task.as_deref().unwrap_or("(no brief)"))
            .or_default() += 1;
        episodes.insert((r.task.as_deref(), &r.rule, &r.sha));
    }
    let mut ranked: Vec<_> = by.into_iter().collect();
    ranked.sort_by(|x, y| y.1.cmp(&x.1).then(x.0.cmp(&y.0)));
    for ((rule, make), n) in ranked {
        let _ = writeln!(out, "  {rule} make {make:<20} {n:>4}");
    }
    let of = |rule: &str| episodes.iter().filter(|e| e.1 == rule).count();
    let _ = writeln!(
        out,
        "episodes (task, rule, kept build): {} (T65 {}, T66 {}, any {})",
        episodes.len(),
        of("T65"),
        of("T66"),
        of("any")
    );
    let _ = writeln!(out, "tasks: {}", tasks.len());
    for (t, n) in tasks {
        let _ = writeln!(out, "  {t} {n}");
    }
    out
}
