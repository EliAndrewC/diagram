// A fix-up builder's make runs from its transcript, and each run's steps from its `Phase` lines: the readers behind [`super::report`],
// whose module says the method.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use karo_check_rounds::checks::arbiter::epoch_iso;
use serde_json::Value;

// The latest a headless launch's first transcript line comes after its dispatch line and is still read as its own, in seconds. The launches
// measured came within 6 s of theirs.
const LAUNCH_S: f64 = 300.0;

// The `Phase` step of the line that gives a crate's `lint --fix` verdict (`STEP` in `rust/gate/crates/rustc/src/rustc/lint/fix.rs`).
const VERDICT: &str = "lint-fix";

// The steps that end a crate-checks run's `lint --fix`: its first build, test or cover line.
const HEAVY: [&str; 4] = ["build", "test", "cover-build", "cover-run"];

// One make run: its span (no end where its background task's notification never came), its targets, its `CRATE=` set, how it ended, whether
// it ended GREEN, and the crates its result's text names clean ([`named_clean`]). A run in the foreground is green where its result is no
// error, one in the background where its notification says `completed`, and either only where nothing in its result says make failed
// ([`says_failed`]).
#[derive(Debug, Clone, PartialEq)]
pub struct Run {
    pub start: f64,
    pub end: Option<f64>,
    pub targets: String,
    pub crates: Vec<String>,
    pub how: String,
    pub killed: bool,
    pub green: bool,
    pub named_clean: Vec<String>,
}

// What make prints on stderr when a target fails or is cut, and what a check prints of a crate it failed.
const MAKE_FAILED: [&str; 2] = ["make: *** ", " FAILED on "];

// Whether a result's `text` says its make failed: make's own line, a check's red line, or an exit other than 0 that the builder echoed
// (`echo exit $?`, `echo exit=$?`). The text is read because a call that ends in such an echo is no error to the harness, whatever make's
// exit; where make's output went to a file, the echoed exit is the only sign.
fn says_failed(text: &str) -> bool {
    MAKE_FAILED.iter().any(|m| text.contains(m))
        || text.lines().any(|l| {
            l.trim()
                .strip_prefix("exit")
                .map(|r| r.trim_start_matches([' ', '=']))
                .and_then(|r| r.parse::<i64>().ok())
                .is_some_and(|code| code != 0)
        })
}

// The crates `text` names lint-fixed clean, each on a line `... lint --fix on <dir>: ... lints clean`, as `make lint-fix` prints it.
#[must_use]
pub fn named_clean(text: &str) -> Vec<String> {
    text.lines()
        .filter(|l| l.contains("lints clean"))
        .filter_map(|l| l.split("lint --fix on ").nth(1)?.split(':').next())
        .map(str::to_owned)
        .collect()
}

// The JSON lines of `text`, others skipped.
#[must_use]
pub fn lines(text: &str) -> Vec<Value> {
    text.lines()
        .filter_map(|l| serde_json::from_str::<Value>(l).ok())
        .collect()
}

// A record's `timestamp` as epoch seconds, None where it has none.
pub(super) fn at(v: &Value) -> Option<f64> {
    v["timestamp"].as_str().map(epoch_iso).filter(|t| *t > 0.0)
}

// The project directory Claude Code keeps a tree's transcripts in: each `/` and `.` of the tree's path a `-`.
#[must_use]
pub fn project_dir(projects: &Path, tree: &str) -> PathBuf {
    projects.join(tree.replace(['/', '.'], "-"))
}

// The transcript of the builder dispatched into `tree` at `dispatched`: the `*.jsonl` of its project directory whose first stamp is
// the earliest within [dispatched, dispatched + `LAUNCH_S`].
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

// A tool result's text: its content when a string, else its first text part's.
fn result_text(c: &Value) -> &str {
    c["content"].as_str().unwrap_or_else(|| {
        c["content"]
            .as_array()
            .and_then(|a| a.iter().find_map(|p| p["text"].as_str()))
            .unwrap_or_default()
    })
}

// The text between `<tag>` and `</tag>` in `text`.
fn tag<'a>(text: &'a str, tag: &str) -> Option<&'a str> {
    let open = format!("<{tag}>");
    let from = text.find(&open)? + open.len();
    let to = text[from..].find(&format!("</{tag}>"))?;
    Some(&text[from..from + to])
}

// The `CRATE=` set of a command, sorted (`CRATE="a b"`, `CRATE='a'` or `CRATE=a`).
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

// What a tool call's result said: its stamp, whether an error, whether a hook blocked it, and whether it ran in the background -
// `Some(moved)`, `moved` where the harness moved it there at its timeout - or `None`, in the foreground.
pub(super) struct Said {
    at: f64,
    pub(super) error: bool,
    pub(super) blocked: bool,
    background: Option<bool>,
    failed: bool,
    clean: Vec<String>,
}

// The results of a transcript's tool calls by tool-use id.
pub(super) fn results(rows: &[Value]) -> BTreeMap<String, Said> {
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
                    background: extra["backgroundTaskId"]
                        .is_string()
                        .then(|| !extra["timedOutAfterMs"].is_null()),
                    failed: says_failed(result_text(c)),
                    clean: named_clean(result_text(c)),
                },
            );
        }
    }
    out
}

// Each background task's first notification by its tool-use id: its stamp and `<status>`.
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

// The make runs of a transcript in order, and the count of make calls a hook blocked (which ran nothing).
#[must_use]
pub fn runs(rows: &[Value]) -> (Vec<Run>, usize) {
    let said = results(rows);
    let notes = notices(rows);
    let (mut out, mut blocked) = (Vec::new(), 0);
    for r in rows.iter().filter(|r| r["type"] == "assistant") {
        let Some(t) = at(r) else { continue };
        for c in r["message"]["content"].as_array().into_iter().flatten() {
            let cmd = c["input"]["command"].as_str().unwrap_or_default();
            let made = karo_base::make::invoked(cmd);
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
            let (end, how, killed, green) = if let Some(moved) = s.background {
                let lead = if moved {
                    "moved at its timeout"
                } else {
                    "background"
                };
                notes.get(id).map_or_else(
                    || (None, format!("{lead}, no end seen"), false, false),
                    |(e, st)| {
                        let green = st == "completed" && !s.failed;
                        (Some(*e), format!("{lead}, {st}"), st == "killed", green)
                    },
                )
            } else {
                let how = if s.error { "error" } else { "done" };
                (Some(s.at), how.to_owned(), false, !s.error && !s.failed)
            };
            out.push(Run {
                start: t,
                end,
                targets: targets.join("+"),
                crates: crates(cmd),
                how,
                killed,
                green,
                named_clean: s.clean.clone(),
            });
        }
    }
    (out, blocked)
}

// One `Phase` line: its step, span, first crate and make target.
#[derive(Debug, Clone, PartialEq)]
pub struct Phase {
    pub step: String,
    pub t0: f64,
    pub t1: f64,
    pub krate: String,
    pub make: String,
    // A `lint-fix` line's crate verdict - `clean`, `red` or `kept` - None on any other line.
    pub verdict: Option<String>,
}

// The `Phase` lines of each of `sids` in the `*.jsonl` files of `events` changed at or after `since`, each sorted by its start.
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
                verdict: v["verdict"].as_str().map(str::to_owned),
            });
        }
    }
    for v in out.values_mut() {
        v.sort_by(|a, b| a.t0.total_cmp(&b.t0));
    }
    out
}

// The length of the union of `spans`, in seconds.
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

// A run's steps in seconds: `lint --fix` whole and by crate, then wait, build, test, cover-build and cover-run (each the union of
// its lines' spans), those with no line left out.
#[derive(Debug, Default, PartialEq)]
pub struct Steps {
    pub lint: Option<(f64, Vec<Lint>)>,
    pub parts: Vec<(&'static str, f64)>,
}

// One crate's `lint --fix` in a run: its seconds, its span and whether it ended CLEAN, its strict lint green.
//
// A crate with a verdict line (step `lint-fix`) is read from it: its span is the crate's, and its verdict says clean, red or KEPT, a crate
// skipped because its strict lint stood green. A kept crate ran no pass, so that line is its only trace.
//
// A crate with none is spanned from its first `slot-small` line to the end of its last turn, and is clean where the run's first build began
// (`make crate-checks` stops at its first red step, so its whole lint step was green), where the run itself ended green, or where its
// result names the crate clean. Without one of these a red lint-only run tells no crate clean: its output mostly does not reach the
// transcript, a builder sending it to a file. A `slot-small` line's code is no help, since it says which slot the pass took and not whether
// the lint was red.
#[derive(Debug, Clone, PartialEq)]
pub struct Lint {
    pub krate: String,
    pub secs: f64,
    pub start: f64,
    pub end: f64,
    pub clean: bool,
    // Skipped: its strict lint stood green, so no pass ran (its verdict line says `kept`).
    pub kept: bool,
}

// The steps of `run` from its builder's `Phase` lines: those of its own make targets starting inside its span (with no end, any after its
// start, the last such line's end taken for its own), so a run of another target beside it in the background lends it none.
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
    let before = |p: &&&Phase| heavy.is_none_or(|h| p.t0 < h);
    let said: Vec<&&Phase> = inside
        .iter()
        .filter(|p| p.step == VERDICT)
        .filter(before)
        .collect();
    // a crate with a verdict line is spanned by it, the rest by their `slot-small` lines
    let small: Vec<&&Phase> = inside
        .iter()
        .filter(|p| p.step == "slot-small" && !said.iter().any(|v| v.krate == p.krate))
        .filter(before)
        .collect();
    let clean = heavy.is_some() || (end.is_some() && run.green);
    let first = small.iter().chain(&said).map(|p| p.t0).reduce(f64::min);
    let lint = first.map(|first| {
        let lint_end = heavy.unwrap_or(stop);
        let mut by: Vec<Lint> = Vec::new();
        let mut starts: Vec<(&str, f64)> = Vec::new();
        for p in &small {
            if starts.last().is_none_or(|(k, _)| *k != p.krate) {
                starts.push((&p.krate, p.t0));
            }
        }
        let ends = starts.iter().skip(1).map(|m| m.1).chain([lint_end]);
        let mut marks: Vec<(&str, f64, f64)> = starts
            .iter()
            .zip(ends)
            .map(|((k, t), e)| (*k, *t, e))
            .collect();
        marks.extend(said.iter().map(|p| (p.krate.as_str(), p.t0, p.t1)));
        marks.sort_by(|a, b| a.1.total_cmp(&b.1));
        for (k, t, next) in marks {
            let verdict = said
                .iter()
                .rev()
                .find(|p| p.krate == k)
                .and_then(|p| p.verdict.as_deref());
            match by.iter_mut().find(|have| have.krate == k) {
                Some(slot) => {
                    slot.secs += next - t;
                    slot.end = next;
                }
                None => by.push(Lint {
                    krate: k.to_owned(),
                    secs: next - t,
                    start: t,
                    end: next,
                    clean: verdict.map_or_else(
                        || clean || run.named_clean.iter().any(|c| c == k),
                        |v| v != "red",
                    ),
                    kept: verdict == Some("kept"),
                }),
            }
        }
        (lint_end - first, by)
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
