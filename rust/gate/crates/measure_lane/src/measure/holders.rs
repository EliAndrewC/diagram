// EACH BUILD-SLOT HOLDER KIND'S MEMORY, FROM THE EVENT LOGS AND THE SAMPLER (470 T50, promoting 470 T45's
// `docs/records/measurements/2026-12-02/470-t45-holder-peaks/holders.py`, which 470 T48's check reruns): `make holder-peaks`.
//
// It reads every `Phase` line of the event logs (`l7r-events/*.jsonl`) whose step compiles or runs tests - `build`,
// `cover-build`, `tool-build`, `guard-cases`, `prewarm`, `lint`, `test`, `cover-run`, `suite`, `check` (477 T629) - and the
// sampler's rows (one every 10 s; their `shared.used`, the figure memguard and the handout line read). A holder's span is its
// step's `[t0, t1]`, its start moved past its own `slot-wait` / `slot-small` waits. A wait's OWNER is the step of its tree and
// make that holds it inside its span and began last before it: a lane gate's make runs its steps side by side, so a wait inside a
// long step (a coverage build) is often a later step's. A `build` or `lint` whose `slot-small` line has code 0 took the small lane; every other build, cover-build,
// tool-build, guard-cases run (470 T78), dependents check (477 T629) and pre-warm a wide slot; a test run, a coverage run and a
// hooks suite take none (461 T252).
//
// The report (`holders/report.rs`): each kind's memory added over its BASE, read ALONE / NO-WIDE / ANY; the least-squares mean a
// live span of each group adds; the high samples by whether a coverage build was live; and, with `--at FROM TO`, each sample of a
// burst with every span live at it. Where the script bounded its neighbor searches (600 spans either side, starts 4,000 s back),
// this searches by the longest span, so a span of any length is found.
//
// `--slots <dir>` (470 T75, `holders/marks.rs`): the slot directory's start marks (470 T49) joined to the `Phase` lines, a mark
// none closes read as a holder killed - a span from its mark to the kill - where a kill-high sample falls in its reach; the marks'
// tally the report's second line. `make holder-peaks` passes the machine's slot directory.

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use l7r_check_rounds::checks::arbiter::epoch_iso;
use l7r_gate_core::record::args::{parse, Spec};
use serde_json::Value;

use super::reply;
use crate::Reply;

mod marks;
mod regression;
mod report;

// A GiB, the unit `shared.used` is read in.
const GIB: f64 = 1_073_741_824.0;
// The window when no `--from` is given: the two days before `--to` (470 T45 read about a day and a half).
const DEFAULT_SECS: f64 = 2.0 * 86_400.0;
// The steps that compile or run tests: a span each.
// `guard-cases` (470 T78): `tests/hooks/guard-cases.sh`'s cargo test of the guard crate, a wide slot's holder, its line written since then.
// `check` (477 T629): `check --dependents`' `cargo check` of each crate built on a changed one (477 T281), a wide slot's holder,
// its line written since then.
const WORK: [&str; 10] = [
    "build",
    "cover-build",
    "tool-build",
    "guard-cases",
    "prewarm",
    "lint",
    "test",
    "cover-run",
    "suite",
    "check",
];
// A wait's slack: a wait owned by a step may start or end this many seconds past it (the logs' stamps are to the millisecond).
const SLACK: f64 = 0.05;

const USAGE: &str = "usage: l7r-gate measure holders (--common <git common dir> | --events <dir> --samples <file>...) [--slots <dir>] [--from ISO] [--to ISO] [--at FROM TO]\n";

// One holder's span, its start past its own waits.
#[derive(Clone, Debug)]
pub(super) struct Span {
    a: f64,
    b: f64,
    kind: String,
    // Its step, one of `WORK`.
    step: &'static str,
    // `wide`, `small` or `none`.
    slot: &'static str,
    clone: String,
    crates: Vec<String>,
}

// One sampler row: when, `shared.used` in GiB, the rustc count, its stamp to the second.
#[derive(Clone, Debug)]
pub(super) struct Row {
    t: f64,
    used: f64,
    rustc: u64,
    utc: String,
}

// A slot wait: its span, whether it is the small lane's, its exit code.
struct Wait {
    a: f64,
    b: f64,
    small: bool,
    code: Option<i64>,
}

// The slot waits by tree (`clone`) and `make`.
type Waits = HashMap<(String, String), Vec<Wait>>;

// The work steps by tree and `make`: each one's start, end and index.
type ByTree = HashMap<(String, String), Vec<(f64, f64, usize)>>;

fn text<'a>(v: &'a Value, key: &str) -> &'a str {
    v[key].as_str().unwrap_or_default()
}

// A step's kind: its step, told apart by the make that ran it (the lane gate's `done` or `land`, the tier's `check-tier`).
fn kind(r: &Value) -> String {
    let make = text(r, "make");
    let by = |tier: &'static str, other: &'static str| match make {
        "check-tier" => tier,
        "done" => "lane gate",
        _ => other,
    };
    match text(r, "step") {
        "build" => format!("test build ({})", by("tier", "builder")),
        "cover-build" => format!(
            "coverage build {} ({})",
            if r["crates"].as_array().map_or(0, Vec::len) >= 10 {
                "workspace"
            } else {
                "1-9 crates"
            },
            if matches!(make, "done" | "land") {
                "lane gate"
            } else {
                "builder"
            }
        ),
        "tool-build" => format!(
            "tool build ({})",
            Some(text(r, "name"))
                .filter(|n| !n.is_empty())
                .unwrap_or("?")
        ),
        "suite" => format!("hooks suite ({})", by("tier", "other")),
        "guard-cases" => format!("guard cases ({})", by("tier", "other")),
        "check" => format!("dependents check ({})", by("tier", "builder")),
        "prewarm" => "pre-warm".to_owned(),
        "lint" => "lint".to_owned(),
        "test" => "test run".to_owned(),
        _ => "coverage run".to_owned(),
    }
}

// The work steps and the waits (by tree and make) of the logs' `Phase` lines ending inside the window, a line copied into two logs
// read once, a scratch run's left out.
fn phases(logs: &[String], (lo, hi): (f64, f64)) -> (Vec<Value>, Waits) {
    let mut seen = std::collections::HashSet::new();
    let (mut work, mut waits) = (Vec::new(), Waits::new());
    for line in logs
        .iter()
        .flat_map(|t| t.lines())
        .filter(|l| l.contains("\"Phase\""))
    {
        let Ok(r) = serde_json::from_str::<Value>(line) else {
            continue;
        };
        let end = epoch_iso(text(&r, "t1"));
        if r["ev"] != "Phase"
            || r.get("t0").is_none()
            || !(lo <= end && end <= hi)
            || r.get("scratch").is_some_and(|s| s != false && !s.is_null())
        {
            continue;
        }
        let (step, clone, make) = (text(&r, "step"), text(&r, "clone"), text(&r, "make"));
        if !seen.insert((
            step.to_owned(),
            text(&r, "t0").to_owned(),
            clone.to_owned(),
            make.to_owned(),
        )) {
            continue;
        }
        if step == "slot-wait" || step == "slot-small" {
            waits
                .entry((clone.to_owned(), make.to_owned()))
                .or_default()
                .push(Wait {
                    a: epoch_iso(text(&r, "t0")),
                    b: end,
                    small: step == "slot-small",
                    code: r["code"].as_i64(),
                });
        } else if WORK.contains(&step) {
            work.push(r);
        }
    }
    (work, waits)
}

// Each work step's span: its start past the waits it owns, its slot by its step and its small-lane wait's code.
fn spans(work: &[Value], mut waits: Waits) -> Vec<Span> {
    let at = |r: &Value| (epoch_iso(text(r, "t0")), epoch_iso(text(r, "t1")));
    let mut by_tree: ByTree = HashMap::new();
    for (idx, r) in work.iter().enumerate() {
        let (a, b) = at(r);
        by_tree
            .entry((text(r, "clone").to_owned(), text(r, "make").to_owned()))
            .or_default()
            .push((a, b, idx));
    }
    let mut owned: HashMap<usize, Vec<Wait>> = HashMap::new();
    for (key, mut ws) in waits.drain() {
        ws.sort_by(|x, y| x.a.total_cmp(&y.a).then(x.b.total_cmp(&y.b)));
        let mut cand = by_tree.remove(&key).unwrap_or_default();
        cand.sort_by(|x, y| {
            x.0.total_cmp(&y.0)
                .then(x.1.total_cmp(&y.1))
                .then(x.2.cmp(&y.2))
        });
        for w in ws {
            let began = cand.partition_point(|c| c.0 <= w.a + SLACK);
            if let Some(&(_, _, idx)) = cand[..began].iter().rev().find(|c| w.b <= c.1 + SLACK) {
                owned.entry(idx).or_default().push(w);
            }
        }
    }
    let mut out: Vec<Span> = work
        .iter()
        .enumerate()
        .map(|(idx, r)| {
            let (mut a, b) = at(r);
            let mut lane = None;
            for w in owned.get(&idx).into_iter().flatten() {
                if w.small {
                    lane = w.code;
                }
                a = a.max(w.b);
            }
            let slot = match text(r, "step") {
                "build" | "lint" if lane == Some(0) => "small",
                "build" | "lint" | "cover-build" | "tool-build" | "guard-cases" | "prewarm"
                | "check" => "wide",
                _ => "none",
            };
            let crates = r["crates"]
                .as_array()
                .filter(|c| !c.is_empty())
                .map_or_else(
                    || vec![text(r, "name").to_owned()],
                    |c| {
                        c.iter()
                            .map(|v| v.as_str().unwrap_or_default().to_owned())
                            .collect()
                    },
                );
            Span {
                a,
                b,
                kind: kind(r),
                step: WORK
                    .iter()
                    .find(|s| **s == text(r, "step"))
                    .copied()
                    .unwrap_or(""),
                slot,
                clone: text(r, "clone").to_owned(),
                crates,
            }
        })
        .collect();
    out.sort_by(|x, y| x.a.total_cmp(&y.a));
    out
}

// The sampler's rows inside the window with a `shared` figure, oldest first.
fn rows(samples: &[String], (lo, hi): (f64, f64)) -> Vec<Row> {
    let mut out: Vec<Row> = samples
        .iter()
        .flat_map(|t| t.lines())
        .filter_map(|l| serde_json::from_str::<Value>(l).ok())
        .filter_map(|s| {
            let utc = Some(text(&s, "utc"))
                .filter(|u| !u.is_empty())
                .unwrap_or(text(&s, "t"));
            let t = epoch_iso(utc);
            (lo <= t && t <= hi).then_some(())?;
            Some(Row {
                t,
                used: s.get("shared")?["used"].as_f64()? / GIB,
                rustc: s["rustc"].as_u64().unwrap_or(0),
                utc: utc.chars().take(19).collect(),
            })
        })
        .collect();
    out.sort_by(|x, y| x.t.total_cmp(&y.t));
    out
}

// The files of a directory whose name passes `keep`, sorted.
fn files(dir: &Path, keep: impl Fn(&str) -> bool) -> Vec<PathBuf> {
    let mut out: Vec<PathBuf> = std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.file_name().and_then(|n| n.to_str()).is_some_and(&keep))
        .collect();
    out.sort();
    out
}

// A file name ending `.jsonl`, as written.
fn is_jsonl(name: &str) -> bool {
    Path::new(name).extension().is_some_and(|e| e == "jsonl")
}

// An epoch second as `YYYY-MM-DDTHH:MM:SSZ`.
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "a window's end, a positive epoch second"
)]
fn stamp(at: f64) -> String {
    let (y, mo, d, h, mi, s) = l7r_base::log::civil(at as u64);
    format!("{y:04}-{mo:02}-{d:02}T{h:02}:{mi:02}:{s:02}Z")
}

fn usage(why: &str) -> Reply {
    reply(
        String::new(),
        format!("{USAGE}l7r-gate measure holders: error: {why}\n"),
        2,
    )
}

fn read_all(paths: &[PathBuf]) -> Result<Vec<String>, String> {
    paths
        .iter()
        .map(|p| {
            std::fs::read(p)
                .map(|b| String::from_utf8_lossy(&b).into_owned())
                .map_err(|e| format!("{}: {e}", p.display()))
        })
        .collect()
}

// `l7r-gate measure holders ...`, `now` the window's end when `--to` is not given.
#[must_use]
pub fn cli(args: &[String], now: f64) -> Reply {
    let p = match parse(
        args,
        &[
            Spec::value("--common"),
            Spec::value("--events"),
            Spec::value("--samples"),
            Spec::value("--from"),
            Spec::value("--to"),
            Spec::value("--slots"),
            Spec::pair("--at"),
        ],
    ) {
        Ok(p) => p,
        Err(why) => return usage(&why),
    };
    let at = |name: &str| (!p.text(name, "").is_empty()).then(|| epoch_iso(p.text(name, "")));
    let to = at("--to").unwrap_or(now);
    let from = at("--from").unwrap_or(to - DEFAULT_SECS);
    if from <= 0.0 || to <= from {
        return usage("--from and --to take ISO UTC stamps, --from the earlier");
    }
    let common = Path::new(p.text("--common", ""));
    let events = if p.has("--events") {
        PathBuf::from(p.text("--events", ""))
    } else {
        common.join("l7r-events")
    };
    let samples: Vec<PathBuf> = if p.has("--samples") {
        p.all("--samples").into_iter().map(PathBuf::from).collect()
    } else {
        files(&events.join("samples"), |n| {
            n.starts_with("mem-samples") && is_jsonl(n)
        })
    };
    let logs = files(&events, is_jsonl);
    if logs.is_empty() || samples.is_empty() {
        return usage(&format!(
            "no event logs or no samples under {} (give --common, or --events and --samples)",
            events.display()
        ));
    }
    let (logs, samples) = match (read_all(&logs), read_all(&samples)) {
        (Ok(l), Ok(s)) => (l, s),
        (Err(e), _) | (_, Err(e)) => return usage(&e),
    };
    let (work, waits) = phases(&logs, (from, to));
    let mut spans = spans(&work, waits);
    let rows = rows(&samples, (from, to));
    // the slot directory's start marks (470 T75), the older file first; a file not there is none
    let holds = p.has("--slots").then(|| {
        let dir = Path::new(p.text("--slots", ""));
        let holds: Vec<String> = ["holds.1.jsonl", "holds.jsonl"]
            .iter()
            .filter_map(|f| std::fs::read(dir.join(f)).ok())
            .map(|b| String::from_utf8_lossy(&b).into_owned())
            .collect();
        let joined = marks::join(&holds, &logs, &spans, &rows, (from, to));
        spans.extend(joined.spans);
        spans.sort_by(|x, y| x.a.total_cmp(&y.a));
        joined.line
    });
    let out = if let Some((a, b)) = p.pair("--at") {
        report::at(&spans, &rows, (epoch_iso(a), epoch_iso(b)))
    } else {
        let out = report::report(&spans, &rows, (&stamp(from), &stamp(to)));
        match (holds, out.split_once('\n')) {
            (Some(line), Some((window, rest))) => format!("{window}\n{line}{rest}"),
            _ => out,
        }
    };
    reply(out, String::new(), 0)
}

#[cfg(test)]
mod tests;
