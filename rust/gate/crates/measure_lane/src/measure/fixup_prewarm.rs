// A LANE FIX-UP'S PRE-WARM, AGAINST ITS BUILDER'S COVERAGE RUNS (468 T277): `l7r-gate measure fixup-prewarm --common <git common
// dir> [--since ISO] [--until ISO]`, behind `make fixup-prewarm`.
//
// WHY: 468 T235 and T257 read it by hand twice, with
// `docs/process/POOL_TREE_PREWARMED/measurements/2026-12-05/468-t235-fixup-cover-prewarm/fixups.sh` and `first_run.sh` and a `cat` of each
// pre-warm log (`docs/process/POOL_TREE_PREWARMED/measurements/2026-12-06/468-t257-cover-prewarm/results.md`). One command reads it by the
// same method:
//
// - A FIX-UP is a `brief` line of `builder-pool.log` with kind `fixup` in the window, a repair counted once, by its first brief. Its
//   WINDOW runs from that brief to its tree's next `release` line (open where none).
// - ITS PRE-WARM is the pool log's `prewarm` line for its tree within 60 s of the brief: `--cover` (468 T255) or not, and its log's
//   name (`prewarm-<repair>.log` where the line names none), read at `<common>/worktrees/<tree's name>/`. From that log
//   (`rustc/prewarm.rs`'s lines): the coverage builds MOVED, those WARMED (`its coverage build is warm`) and FAILED (one killed as hung too, 468 T279), the gate's RED
//   crates asked first, and how it ENDED - its stop line (its ceiling, the tree moved, a coverage run or a run of the checks took the
//   rest) and the coverage builds that line leaves, else all done or no end line, the builds not reported counted left.
// - ITS BUILDS are the `Phase` lines of `<common>/l7r-events/*.jsonl` on its tree in its window, a line repeated across the logs
//   counted once: the pre-warm's own (`make` and step `prewarm`), and the builder's `make crate-checks` `cover-build` and `cover-run`.
//   A pre-warm line carries no pid, so an earlier pre-warm's last builds on the tree after the brief are counted with it (r277's 3,
//   2026-12-06). ITS FIRST COVERAGE RUN is T235's: the cover-build lines from the first that follow each other within 2 s, summed.
//   Its cover-build and cover-run minutes are wall time, the lines' spans joined, as `make fixup-builders` reads them. Each crate of
//   its cover-build lines is WARM where the log says its coverage build is, at the end of its last pre-warm build line.

use std::collections::HashSet;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use l7r_check_rounds::checks::arbiter::epoch_iso;
use l7r_gate_core::record::args::{parse, Spec};
use serde_json::Value;

use super::fixup_builders::transcript::{lines, union};
use super::fixup_builders::{clock, min, stamp};
use super::{median, reply};
use crate::Reply;

const USAGE: &str =
    "usage: l7r-gate measure fixup-prewarm --common <git common dir> [--since ISO] [--until ISO]\n";

// The window's length when no `--since` is given: a day before its end.
const DAY_S: f64 = 86_400.0;
// How far the pool log's `prewarm` line may stand from its brief (both are written by one handout, in the same second).
const PREWARM_LINE_S: f64 = 60.0;
// T235's first coverage run: cover-build lines whose start follows the last's end within this many seconds.
const ONE_RUN_S: f64 = 2.0;

// What a pre-warm's log says of its coverage builds.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Log {
    // The coverage builds it counted moved, None where it asked none.
    pub moved: Option<usize>,
    // The crates whose coverage build it warmed, in order.
    pub warmed: Vec<String>,
    // The coverage builds that exited nonzero or were killed past `L7R_PREWARM_HUNG` (468 T279).
    pub failed: usize,
    // The coverage builds left unbuilt.
    pub left: usize,
    // How it ended.
    pub ended: String,
    // The gate's red crates whose coverage builds it asked first.
    pub red: Vec<String>,
}

// The number a line's text holds just before `before`.
fn count_before(line: &str, before: &str) -> Option<usize> {
    let head = &line[..line.find(before)?];
    head.rsplit(' ').next()?.parse().ok()
}

// A pre-warm log's coverage builds read.
#[must_use]
pub fn read_log(text: &str) -> Log {
    let mut log = Log::default();
    let mut stop: Option<(String, usize)> = None;
    for line in text.lines() {
        let Some(said) = line.strip_prefix("prewarm: ") else {
            continue;
        };
        if said.contains(" crate(s) whose coverage build moved since ") {
            log.moved = count_before(line, " crate(s) whose coverage build moved");
        } else if let Some(red) = said
            .strip_prefix("the gate's red crate(s) ")
            .and_then(|r| r.strip_suffix(" - their coverage build(s) asked first"))
        {
            log.red = red.split(' ').map(str::to_owned).collect();
        } else if let Some((name, _)) = said.split_once(" - its coverage build is warm (") {
            log.warmed.push(name.to_owned());
        } else if said.contains(" - cargo test --no-run --lib (coverage) exited ")
            || said.contains(" - its coverage build ran past ")
        {
            log.failed += 1;
        } else {
            let ended = if let Some(rest) = said.strip_prefix("stopped at its ceiling of ") {
                format!(
                    "stopped at its ceiling of {}",
                    rest.split(" (").next().unwrap_or_default()
                )
            } else if said.starts_with("the tree moved from ") {
                "the tree moved".to_owned()
            } else if said.starts_with("a coverage run started in this tree") {
                "a coverage run took the rest".to_owned()
            } else if said
                .starts_with("a run of the checks started in this tree and has the build from here")
            {
                "a run of the checks took the rest".to_owned()
            } else {
                continue;
            };
            stop = Some((
                ended,
                count_before(line, " coverage build(s) ").unwrap_or(0),
            ));
        }
    }
    let Some(moved) = log.moved else {
        "no coverage builds asked".clone_into(&mut log.ended);
        return log;
    };
    (log.ended, log.left) = stop.unwrap_or_else(|| {
        let left = moved.saturating_sub(log.warmed.len() + log.failed);
        let ended = if left == 0 { "all done" } else { "no end line" };
        (ended.to_owned(), left)
    });
    log
}

// One `Phase` line read.
struct Phase {
    clone: String,
    make: String,
    step: String,
    t0: f64,
    t1: f64,
    crates: Vec<String>,
    compiled: u64,
    code: i64,
}

impl Phase {
    fn is(&self, make: &str, step: &str) -> bool {
        self.make == make && self.step == step
    }
}

// The pre-warm and coverage `Phase` lines of the `*.jsonl` logs in `events` changed at or after `since`, once each.
fn phases(events: &Path, since: f64) -> Vec<Phase> {
    let (mut out, mut seen) = (Vec::new(), HashSet::new());
    let mut paths: Vec<PathBuf> = std::fs::read_dir(events)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| {
            e.metadata()
                .and_then(|m| m.modified())
                .ok()
                .and_then(|m| m.duration_since(std::time::UNIX_EPOCH).ok())
                .is_some_and(|d| d.as_secs_f64() >= since)
        })
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|x| x == "jsonl"))
        .collect();
    paths.sort();
    for path in paths {
        for v in lines(&std::fs::read_to_string(path).unwrap_or_default()) {
            let text = |k: &str| v[k].as_str().unwrap_or_default().to_owned();
            let (make, step) = (text("make"), text("step"));
            let wanted = (make == "prewarm" && step == "prewarm")
                || (make == "crate-checks" && (step == "cover-build" || step == "cover-run"));
            if v["ev"] != "Phase"
                || !wanted
                || !seen.insert((
                    text("t0"),
                    text("clone"),
                    step.clone(),
                    make.clone(),
                    v["crates"].to_string(),
                ))
            {
                continue;
            }
            out.push(Phase {
                clone: text("clone"),
                t0: epoch_iso(&text("t0")),
                t1: epoch_iso(&text("t1")),
                crates: v["crates"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter_map(Value::as_str)
                    .map(str::to_owned)
                    .collect(),
                compiled: v["compiled"].as_u64().unwrap_or(0),
                code: v["code"].as_i64().unwrap_or(0),
                make,
                step,
            });
        }
    }
    out.sort_by(|a, b| a.t0.total_cmp(&b.t0));
    out
}

// `n` and its noun, plural but at one.
fn many(n: usize, noun: &str) -> String {
    format!("{n} {noun}{}", if n == 1 { "" } else { "s" })
}

// A line's `utc` as epoch seconds.
fn utc(v: &Value) -> f64 {
    epoch_iso(v["utc"].as_str().unwrap_or_default())
}

// The window's sums.
#[derive(Default)]
struct Sums {
    cover: usize,
    warmed: usize,
    moved: usize,
    first: Vec<f64>,
}

// The first coverage run's line of `cover` (the fix-up's cover-build lines), its start, or None where it has none.
fn first_run(out: &mut String, cover: &[&Phase], briefed: f64, sums: &mut Sums) -> Option<f64> {
    let Some(first) = cover.first() else {
        out.push_str("  first coverage run: none\n");
        return None;
    };
    let (mut n, mut crates, mut compiled, mut secs, mut code, mut end) =
        (0, 0, 0, 0.0, 0, first.t0);
    for p in cover {
        if p.t0 - end > ONE_RUN_S {
            break;
        }
        (n, crates, compiled, secs, end) = (
            n + 1,
            crates + p.crates.len(),
            compiled + p.compiled,
            secs + p.t1 - p.t0,
            p.t1,
        );
        code = if code == 0 { p.code } else { code };
    }
    sums.first.push(secs);
    let _ = writeln!(
        out,
        "  first coverage run: {}, {} min after the brief - {}, {}, {compiled} compiled, {secs:.0} s, code {code}",
        clock(first.t0),
        min(first.t0 - briefed),
        many(n, "line"),
        many(crates, "crate")
    );
    Some(first.t0)
}

// The pre-warm's lines of fix-up `repair` on `tree` from its pool line `pw`, and its log read (empty where none was read).
fn prewarm(
    out: &mut String,
    common: &Path,
    (tree, repair, pw): (&str, &str, &Value),
    sums: &mut Sums,
) -> Log {
    let detail = pw["detail"].as_str().unwrap_or_default();
    let _ = writeln!(out, "  pre-warm: {detail}");
    let parts: Vec<&str> = detail.split(", ").collect();
    if parts.contains(&"--cover") {
        sums.cover += 1;
        let name = parts
            .iter()
            .find_map(|p| p.strip_prefix("log "))
            .map_or_else(|| format!("prewarm-{repair}.log"), str::to_owned);
        let path = common
            .join("worktrees")
            .join(Path::new(tree).file_name().unwrap_or_default())
            .join(name);
        if let Ok(text) = std::fs::read_to_string(&path) {
            let log = read_log(&text);
            let moved = log.moved.unwrap_or(0);
            (sums.moved, sums.warmed) = (sums.moved + moved, sums.warmed + log.warmed.len());
            let failed = if log.failed > 0 {
                format!(", failed {}", log.failed)
            } else {
                String::new()
            };
            let _ = writeln!(
                out,
                "  coverage builds: moved {moved}, warmed {}{failed}, left {} - {}",
                log.warmed.len(),
                log.left,
                log.ended
            );
            if !log.red.is_empty() {
                let _ = writeln!(out, "  red crates asked first: {}", log.red.join(" "));
            }
            log
        } else {
            let _ = writeln!(out, "  its log {}: not found", path.display());
            Log::default()
        }
    } else {
        out.push_str("  coverage builds: none asked (no --cover)\n");
        Log::default()
    }
}

// One fix-up's lines: its brief `b` on `tree`, its pre-warm line `pw`, its tree's release `end` and its `Phase` lines `own`.
fn fixup(
    out: &mut String,
    common: &Path,
    (b, pw, end): (&Value, Option<&Value>, Option<f64>),
    own: &[&Phase],
    sums: &mut Sums,
) {
    let (tree, repair, briefed) = (
        b["tree"].as_str().unwrap_or_default(),
        b["repair"].as_str().unwrap_or_default(),
        utc(b),
    );
    let _ = writeln!(
        out,
        "{repair}  tree {tree}  briefed {}, released {}",
        clock(briefed),
        end.map_or_else(|| "-".to_owned(), clock)
    );
    let log = if let Some(pw) = pw {
        prewarm(out, common, (tree, repair, pw), sums)
    } else {
        out.push_str("  pre-warm: none in the pool's log\n");
        Log::default()
    };
    let builds: Vec<&&Phase> = own.iter().filter(|p| p.is("prewarm", "prewarm")).collect();
    match builds.iter().map(|p| p.t1).max_by(f64::total_cmp) {
        Some(last) => {
            let _ = writeln!(
                out,
                "  pre-warm builds: {}, the last ending {}, {} min after the brief",
                builds.len(),
                clock(last),
                min(last - briefed)
            );
        }
        None => out.push_str("  pre-warm builds: 0\n"),
    }
    let cover: Vec<&Phase> = own
        .iter()
        .copied()
        .filter(|p| p.is("crate-checks", "cover-build"))
        .collect();
    let started = first_run(out, &cover, briefed, sums);
    let mut crates: Vec<&str> = Vec::new();
    for c in cover.iter().flat_map(|p| &p.crates) {
        if !crates.contains(&c.as_str()) {
            crates.push(c);
        }
    }
    if !crates.is_empty() {
        let each: Vec<String> = crates
            .iter()
            .map(|c| {
                let at = builds
                    .iter()
                    .filter(|p| p.crates.iter().any(|x| x == c))
                    .map(|p| p.t1)
                    .max_by(f64::total_cmp);
                match at.filter(|_| log.warmed.iter().any(|w| w == c)) {
                    Some(t) => format!(
                        "{c} warm {} min after the brief{}",
                        min(t - briefed),
                        if started.is_some_and(|s| t > s) {
                            ", after its first coverage run began"
                        } else {
                            ""
                        }
                    ),
                    None => format!("{c} not warmed"),
                }
            })
            .collect();
        let _ = writeln!(out, "  its coverage runs' crates: {}", each.join("; "));
    }
    let run: Vec<&&Phase> = own
        .iter()
        .filter(|p| p.is("crate-checks", "cover-run"))
        .collect();
    // wall time: the families of one run build and run side by side, so their spans are joined, not summed (`make fixup-builders`)
    let span = |ps: &[&Phase]| union(ps.iter().map(|p| (p.t0, p.t1)).collect());
    let _ = writeln!(
        out,
        "  cover-build {} min ({}), cover-run {} min ({})",
        min(span(&cover)),
        many(cover.len(), "line"),
        min(span(&run.iter().map(|p| **p).collect::<Vec<_>>())),
        many(run.len(), "line")
    );
}

// The report over the git common directory `common` in `window`.
#[must_use]
pub fn report(common: &Path, window: (f64, f64)) -> String {
    let pool = lines(&std::fs::read_to_string(common.join("builder-pool.log")).unwrap_or_default());
    let mut seen = HashSet::new();
    let briefs: Vec<&Value> = pool
        .iter()
        .filter(|v| {
            v["event"] == "brief" && v["kind"] == "fixup" && (window.0..window.1).contains(&utc(v))
        })
        .filter(|v| seen.insert(v["repair"].to_string()))
        .collect();
    let all = phases(&common.join("l7r-events"), window.0);
    let mut out = format!(
        "fix-up pre-warms {}..{} (a fixup brief in the pool's log, each repair by its first; 468 T235's and T257's method): {}\n",
        stamp(window.0),
        stamp(window.1),
        briefs.len()
    );
    let mut sums = Sums::default();
    for b in &briefs {
        let (tree, at) = (&b["tree"], utc(b));
        let end = pool
            .iter()
            .find(|v| v["event"] == "release" && v["tree"] == *tree && utc(v) > at)
            .map(utc);
        let pw = pool.iter().find(|v| {
            v["event"] == "prewarm" && v["tree"] == *tree && (utc(v) - at).abs() <= PREWARM_LINE_S
        });
        let stop = end.unwrap_or(f64::INFINITY);
        let own: Vec<&Phase> = all
            .iter()
            .filter(|p| *tree == p.clone.as_str() && p.t0 >= at && p.t0 < stop)
            .collect();
        fixup(&mut out, common, (b, pw, end), &own, &mut sums);
    }
    let runs = if sums.first.is_empty() {
        "first coverage run: none".to_owned()
    } else {
        format!(
            "first coverage run median {:.0} s over {}",
            median(&mut sums.first.clone()),
            sums.first.len()
        )
    };
    let _ = writeln!(
        out,
        "window: {}, {} with a coverage pre-warm; coverage builds warmed {} of {} moved; {runs}",
        many(briefs.len(), "fix-up"),
        sums.cover,
        sums.warmed,
        sums.moved
    );
    out
}

fn usage(why: &str) -> Reply {
    reply(
        String::new(),
        format!("{USAGE}l7r-gate measure fixup-prewarm: error: {why}\n"),
        2,
    )
}

// `l7r-gate measure fixup-prewarm --common <dir> [--since ISO] [--until ISO]`, `now` the window's end when `--until` is not given.
#[must_use]
pub fn cli(args: &[String], now: f64) -> Reply {
    let p = match parse(
        args,
        &[
            Spec::value("--common"),
            Spec::value("--since"),
            Spec::value("--until"),
        ],
    ) {
        Ok(p) => p,
        Err(why) => return usage(&why),
    };
    let at = |name: &str| (!p.text(name, "").is_empty()).then(|| epoch_iso(p.text(name, "")));
    let until = at("--until").unwrap_or(now);
    let since = at("--since").unwrap_or(until - DAY_S);
    if since <= 0.0 || until <= since {
        return usage("--since and --until take ISO UTC stamps, --since the earlier");
    }
    let common = PathBuf::from(p.text("--common", ""));
    if !common.join("builder-pool.log").is_file() {
        return usage(&format!(
            "--common {}: no builder-pool.log there",
            common.display()
        ));
    }
    reply(report(&common, (since, until)), String::new(), 0)
}

#[cfg(test)]
mod tests;
