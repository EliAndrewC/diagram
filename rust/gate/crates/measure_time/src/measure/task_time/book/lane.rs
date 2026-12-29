// The landing lane's batch runs, booked. The lane's runner is detached (`make lane-start`), so the gate it runs in the lane's
// own tree meets no session's tool call, and the `Phase` lines it writes there would be tied to no run and leave each batch's
// row empty.
//
// They are booked from the lane log instead (`karo-lane/lane.jsonl` in the clone's git directory). Each `run` line gives a span
// - its `utc` the end, its `minutes` back from it - and the lane tree's `Phase` lines that start inside it are that run's. They
// are tagged ([`tag`]) before the runs are tied, so that no session's run takes them too. The union of their spans (the lines
// nest and run side by side) is booked as minutes of one category, [`LANE_GATE`], and never as blocking: no session runs the
// lane, and what a task waited on a landing is on the tasks' side (`task_time/cross.rs`).
//
// The key is the batch the run attempted ([`key_of`]): the landing's own batch where a landing attempt starts inside the run;
// else that of another run of the same lane batch, since a batch's first attempt can write no landing line where its re-runs
// do; else the lane batch's own key (`second tier: lane-21`), a row the second tier's table names apart.

use std::collections::HashMap;
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};

use serde_json::Value;

use super::super::super::events::{get, is, or_s, ts, Event};
use super::super::super::where_time::columns::SLOT_WAIT;
use super::super::tiers::dir_name;
use super::tier::{Batch, TIER};
use super::{Cell, Key, Ledger};

// The category the lane's lines are booked to.
pub const LANE_GATE: &str = "the lane's batch runs (its tree's make=done and make=land lines)";

// The field [`tag`] writes on a lane run's `Phase` line (`<batch> <n>`). The code that ties lines to runs
// (`where_time/columns/ran.rs`) skips a line that carries it.
pub const TAG: &str = "lane_run";

// Seconds a line may start before its run's span, since the lane log's `minutes` are rounded to a tenth (3 s either way).
const SLACK: f64 = 6.0;

// One `run` line of a lane log.
#[derive(Debug, Clone, PartialEq)]
pub struct LaneRun {
    // The lane's tree, its directory's name (`land`).
    pub tree: String,
    // The lane's batch (`lane-13`).
    pub batch: String,
    // The attempt's number within it.
    pub n: u64,
    // Its start: its end less its minutes.
    pub t0: f64,
    // Its end (the line's `utc`).
    pub t1: f64,
}

impl LaneRun {
    // The tag its lines carry.
    fn id(&self) -> String {
        format!("{} {}", self.batch, self.n)
    }

    // Whether `t` falls in its span.
    fn holds(&self, t: f64) -> bool {
        self.t0 - SLACK <= t && t <= self.t1 + 1.0
    }
}

// The lines of one lane log's `text` that write the event `event`. They are read one at a time: a log is 15 MB, few of them lines read here.
fn events_of(text: impl BufRead, event: &'static str) -> impl Iterator<Item = Value> {
    text.split(b'\n')
        .map_while(Result::ok)
        .filter_map(|l| serde_json::from_slice::<Value>(&l).ok())
        .filter(move |v| v.get("event").and_then(Value::as_str) == Some(event))
}

// The lane log under the git directory `git`; none where it cannot be opened.
fn log_in(git: &Path) -> Option<BufReader<File>> {
    File::open(git.join("karo-lane/lane.jsonl"))
        .ok()
        .map(BufReader::new)
}

// The `run` lines of one lane log's `text`, its tree `tree`.
#[must_use]
pub fn read(text: impl BufRead, tree: &str) -> Vec<LaneRun> {
    events_of(text, "run")
        .filter_map(|v| {
            let batch = v.get("batch").and_then(Value::as_str)?.to_owned();
            let t1 = ts(v.get("utc").and_then(Value::as_str)?).ok()?;
            let minutes = v.get("minutes").and_then(Value::as_f64)?;
            Some(LaneRun {
                tree: tree.to_owned(),
                batch,
                n: v.get("n").and_then(Value::as_u64).unwrap_or(0),
                t0: t1 - minutes * 60.0,
                t1,
            })
        })
        .collect()
}

// Every lane log's runs under the git directories of `bases`, each directory once (the bases are one a git directory).
#[must_use]
pub fn of(bases: &[PathBuf]) -> Vec<LaneRun> {
    let mut out = Vec::new();
    for base in bases {
        let git = karo_text::layout::common_git_dir(base);
        let git = std::fs::canonicalize(&git).unwrap_or(git);
        let Some(text) = log_in(&git) else {
            continue;
        };
        // the tree by the layout's own word: a name spelled out here would match no line once the layout moves the tree
        let tree = karo_text::layout::Layout::from_common(&git).role_tree("land");
        out.extend(read(text, &dir_name(&tree.display().to_string())));
    }
    out
}

// Lane runs found by their tree and a time inside them. The lane's log holds every run there ever was, and each line of a window asks.
struct ByTree<'a>(HashMap<&'a str, (f64, Vec<(usize, &'a LaneRun)>)>);

impl<'a> ByTree<'a> {
    fn of(runs: &'a [LaneRun]) -> Self {
        // each tree's longest run, and its runs by their ends, each with its place in the log
        let mut by: HashMap<&str, (f64, Vec<(usize, &LaneRun)>)> = HashMap::new();
        for (i, r) in runs.iter().enumerate() {
            let own = by.entry(r.tree.as_str()).or_default();
            own.0 = own.0.max(r.t1 - r.t0);
            own.1.push((i, r));
        }
        for (_, own) in by.values_mut() {
            own.sort_by(|a, b| a.1.t1.total_cmp(&b.1.t1));
        }
        Self(by)
    }

    // The first run of the log that held `tree` at `t`.
    fn at(&self, tree: &str, t: f64) -> Option<&'a LaneRun> {
        let (longest, own) = self.0.get(tree)?;
        // one that ends later than the longest run after `t` had not begun
        own[own.partition_point(|(_, r)| r.t1 + 1.0 < t)..]
            .iter()
            .take_while(|(_, r)| r.t1 - longest - SLACK <= t)
            .filter(|(_, r)| r.holds(t))
            .min_by_key(|(i, _)| *i)
            .map(|(_, r)| *r)
    }
}

// Tags with [`TAG`] each `Phase` line of `aside` that a lane run wrote: its tree the run's, its start inside the run's span.
pub fn tag(aside: &mut [Event], runs: &[LaneRun]) {
    let by_tree = ByTree::of(runs);
    for e in aside.iter_mut().filter(|e| is(e, "ev", "Phase")) {
        let (tree, t0) = (dir_name(&or_s(e, "clone")), ts(&or_s(e, "t0")));
        let Ok(t0) = t0 else {
            continue;
        };
        if let Some(r) = by_tree.at(&tree, t0) {
            e.insert(TAG, &Value::String(r.id()));
        }
    }
}

// The batch a run attempted: that of the landing whose attempt starts inside it, else that of another run of its lane batch,
// else the lane batch's own.
#[must_use]
pub fn key_of(r: &LaneRun, runs: &[LaneRun], batches: &[Batch]) -> Key {
    let landing = |r: &LaneRun| {
        batches
            .iter()
            .find(|b| b.attempts.iter().any(|a| r.holds(a.t0) && a.t0 <= r.t1))
            .map(Batch::key)
    };
    landing(r)
        .or_else(|| {
            runs.iter()
                .filter(|o| o.batch == r.batch && o.tree == r.tree)
                .find_map(landing)
        })
        .unwrap_or_else(|| ("-".to_owned(), format!("{TIER}{}", r.batch)))
}

// The lane's tagged lines of `aside` booked into `l` over `(lo, hi)`: for each run, the union of their spans, as minutes of
// [`LANE_GATE`] under the run's batch ([`key_of`]), no blocking.
pub fn book(
    l: &mut Ledger,
    aside: &[Event],
    runs: &[LaneRun],
    batches: &[Batch],
    (lo, hi): (f64, f64),
) {
    // the tagged lines by their tag, read once: a scan of every line for each run took over a quarter of `make task-time`'s
    // instructions
    let mut tagged: HashMap<String, Vec<&Event>> = HashMap::new();
    for p in aside {
        if let Value::String(t) = get(p, TAG) {
            tagged.entry(t).or_default().push(p);
        }
    }
    for r in runs {
        let Some(lines) = tagged.get(r.id().as_str()) else {
            continue;
        };
        let own: Vec<&Event> = lines
            .iter()
            .copied()
            .filter(|p| r.tree == dir_name(&or_s(p, "clone")))
            .collect();
        book_split(l, &key_of(r, runs, batches), LANE_GATE, &own, (lo, hi));
    }
}

// `lines` booked into `l` under `key` over `(lo, hi)` as minutes, no blocking: the union of their `slot-wait` lines' spans as
// [`SLOT_WAIT`], the rest of their spans' union as `cat`. A wait on a build slot is the slot's, whichever runner waited: a
// session's own run takes it out of its step the same way ([`super::super::super::where_time::columns::PHASE_COLUMNS`]).
pub fn book_split(l: &mut Ledger, key: &Key, cat: &str, lines: &[&Event], (lo, hi): (f64, f64)) {
    let mut all = Vec::new();
    let mut waits = Vec::new();
    for p in lines {
        let at = |k: &str| get(p, k).as_str().and_then(|t| ts(t).ok());
        let (Some(a), Some(b)) = (at("t0"), at("t1")) else {
            continue;
        };
        let span = (a.max(lo), b.min(hi));
        all.push(span);
        if is(p, "step", "slot-wait") {
            waits.push(span);
        }
    }
    let waited = union(waits);
    for (c, secs) in [(SLOT_WAIT, waited), (cat, union(all) - waited)] {
        if secs > 0.0 {
            let cell = Cell {
                min: secs,
                ..Cell::default()
            };
            l.add(key, c, "", cell);
        }
    }
}

// The seconds the union of `spans` covers, an empty or reversed span none.
#[must_use]
pub fn union(mut spans: Vec<(f64, f64)>) -> f64 {
    spans.retain(|(a, b)| b > a);
    spans.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut secs = 0.0;
    let mut reach = f64::NEG_INFINITY;
    for (a, b) in spans {
        let from = a.max(reach);
        if b > from {
            secs += b - from;
        }
        reach = reach.max(b);
    }
    secs
}

// The lane batches booked under their own key - no landing line found for any of their runs - with their cells' total.
#[must_use]
pub fn own_rows(l: &Ledger) -> Vec<(String, Cell)> {
    let mut out: Vec<(String, Cell)> = Vec::new();
    for ((k, _, _), c) in l
        .cells
        .iter()
        .filter(|((k, _, _), _)| k.0 == "-" && k.1.starts_with(TIER))
    {
        let name = k.1.trim_start_matches(TIER).to_owned();
        match out.iter_mut().find(|(n, _)| *n == name) {
            Some((_, t)) => {
                t.min += c.min;
                t.block += c.block;
            }
            None => out.push((name, *c)),
        }
    }
    out.sort_by(|a, b| a.0.cmp(&b.0));
    out
}

// The lane's own moves: the time and the kind (`moot`) of each `move` line in one lane log's `text`. A move is a routine step
// the runner took in place of waking the session (`rust/gate/crates/lane_dispatch/src/moves.rs`), counted beside the second
// tier's table.
#[must_use]
pub fn moves_in(text: impl BufRead) -> Vec<(f64, String)> {
    events_of(text, "move")
        .filter_map(|v| {
            let at = ts(v.get("utc").and_then(Value::as_str)?).ok()?;
            Some((at, v.get("move").and_then(Value::as_str)?.to_owned()))
        })
        .collect()
}

// Every lane log's moves under the git directories of `bases`, each directory once.
#[must_use]
pub fn moves_of(bases: &[PathBuf]) -> Vec<(f64, String)> {
    let mut seen = Vec::new();
    let mut out = Vec::new();
    for base in bases {
        let git = karo_text::layout::common_git_dir(base);
        let git = std::fs::canonicalize(&git).unwrap_or(git);
        if seen.contains(&git) {
            continue;
        }
        out.extend(log_in(&git).map(moves_in).unwrap_or_default());
        seen.push(git);
    }
    out
}

// The line counting the moves of `moves` inside `(lo, hi)`, by move; nothing where none falls inside.
pub fn moves_line(out: &mut String, moves: &[(f64, String)], (lo, hi): (f64, f64)) {
    let mut by: Vec<(String, usize)> = Vec::new();
    for (_, m) in moves.iter().filter(|(t, _)| lo <= *t && *t <= hi) {
        match by.iter_mut().find(|(k, _)| k == m) {
            Some((_, n)) => *n += 1,
            None => by.push((m.clone(), 1)),
        }
    }
    if by.is_empty() {
        return;
    }
    by.sort();
    let total: usize = by.iter().map(|(_, n)| n).sum();
    let each: Vec<String> = by.iter().map(|(k, n)| format!("{n} {k}")).collect();
    let _ = std::fmt::Write::write_fmt(
        out,
        format_args!(
            "\nThe lane's own moves, made by its runner in place of waking the session (468 T77): {total} - {}.\n",
            each.join(", ")
        ),
    );
}
