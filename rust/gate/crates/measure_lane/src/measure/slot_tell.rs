// `make slot-tell [FROM=] [TO=] [REPLAY=1]`: how the pool trees' one-crate builds and checks were told, read from the event logs. Before
// such a build starts, `rust/gate/crates/rustc/src/rustc/kept/alone.rs` tells whether it will compile its one crate alone (the small
// lane), nothing (no slot), or more (told wide: a wide slot, which it may wait for), and logs that as a `slot-tell` line. The first two
// are counted here as told short. Builds told wide that then compiled one crate waited for a wide slot they did not need; this counts
// them and says why.
//
// - The join (`join.rs`): each pool tree's one-crate `build` and `check` `Phase` line joined to the `slot-tell` line that told it, counted
//   by its telling and the crates it compiled, with the minutes it waited for a slot; and those told wide that compiled one crate, by
//   the reasons their `wide` field names.
// - The replay (`replay.rs`; `--replay`): the telling replayed over the same lines by two rules, each tree's contents read from its
//   reflog (`contents.rs`), to compare what each rule would have told.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use l7r_check_rounds::checks::arbiter::epoch_iso;
use l7r_gate_core::record::args::{parse, Spec};
use serde_json::Value;

use super::reply;
use super::tool_builds::count::builder_tree;
use crate::Reply;

pub mod contents;
pub mod join;
pub mod replay;

const USAGE: &str =
    "usage: l7r-gate measure slot-tell --common <git common dir> [--from ISO] [--to ISO] [--replay]\n";
// The window when no `--from` is given: the day before `--to`. A log last written more than a day before the window is not read.
const DAY: f64 = 86_400.0;
// The steps read: the telling, the builds and checks it told, their waits, and the pre-warm's builds (which only the replay uses).
const STEPS: [&str; 5] = ["slot-tell", "build", "check", "slot-wait", "prewarm"];

// One `Phase` line of a pool tree: its step, `t0` as written, its span in epoch seconds, its exit code, the crates it compiled, the
// crates it was for, its `wide` field (why it was told wide) and the make that asked it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Line {
    pub step: String,
    pub t0: String,
    pub a: f64,
    pub b: f64,
    pub code: Option<i64>,
    pub compiled: Option<i64>,
    pub crates: Vec<String>,
    pub wide: Vec<String>,
    pub make: String,
}

// Each pool tree's lines (`b<N>`), oldest first.
pub type Trees = BTreeMap<String, Vec<Line>>;

fn texts(v: &Value) -> Vec<String> {
    v.as_array()
        .into_iter()
        .flatten()
        .filter_map(|x| x.as_str().map(str::to_owned))
        .collect()
}

// The window's lines of the logs' texts by tree, each tree's oldest first.
#[must_use]
pub fn read(logs: &[String], (lo, hi): (f64, f64)) -> Trees {
    let mut trees = Trees::new();
    let lines = logs
        .iter()
        .flat_map(|l| l.lines())
        .filter(|l| l.contains("\"Phase\"") && l.contains("/.worktrees/b"));
    for l in lines {
        let Ok(r) = serde_json::from_str::<Value>(l) else {
            continue;
        };
        let text = |k: &str| r[k].as_str().unwrap_or_default().to_owned();
        let (step, a) = (text("step"), epoch_iso(&text("t0")));
        let Some(tree) = builder_tree(&text("clone")).map(str::to_owned) else {
            continue;
        };
        if r["ev"] != "Phase" || !STEPS.contains(&step.as_str()) || a < lo || a >= hi {
            continue;
        }
        trees.entry(tree).or_default().push(Line {
            step,
            t0: text("t0"),
            a,
            b: epoch_iso(&text("t1")),
            code: r["code"].as_i64(),
            compiled: r["compiled"].as_i64(),
            crates: texts(&r["crates"]),
            wide: texts(&r["wide"]),
            make: text("make"),
        });
    }
    for ev in trees.values_mut() {
        ev.sort_by(|x, y| x.a.total_cmp(&y.a));
    }
    trees
}

// Is `x` the telling of `r`: a `slot-tell` for the same crates ending within 3 s of its start?
#[must_use]
pub fn tells(x: &Line, r: &Line) -> bool {
    x.step == "slot-tell" && x.crates == r.crates && (x.b - r.a).abs() < 3.0
}

// The seconds `r` waited for a slot: the tree's `slot-wait` lines within its span, a second's slack each side.
#[must_use]
pub fn waited<'a>(ev: impl IntoIterator<Item = &'a Line>, r: &Line) -> f64 {
    ev.into_iter()
        .filter(|x| x.step == "slot-wait" && x.a >= r.a - 1.0 && x.b <= r.b + 1.0)
        .map(|x| x.b - x.a)
        .sum()
}

// The crates a line compiled, as the tables class them: `?` none written, 0, 1 or `2+`.
#[must_use]
pub fn compiled(n: Option<i64>) -> String {
    match n {
        None => "compiled ?".to_owned(),
        Some(n) if n >= 2 => "compiled 2+".to_owned(),
        Some(n) => format!("compiled {n}"),
    }
}

// Seconds as a whole number, a rounded -0 written 0.
#[must_use]
pub fn secs(x: f64) -> String {
    format!("{:.0}", x.round() + 0.0)
}

// `t0` from its month to the character `end` (`12-20T09:10:54` at 19).
#[must_use]
pub fn stamp(t0: &str, end: usize) -> &str {
    t0.get(5..end).unwrap_or(t0)
}

// Counts and seconds waited by a key of words.
#[derive(Default)]
pub struct Tally(pub BTreeMap<Vec<String>, (usize, f64)>);

impl Tally {
    pub fn add(&mut self, key: &[&str], wait: f64) {
        let e = self
            .0
            .entry(key.iter().map(|k| (*k).to_owned()).collect())
            .or_default();
        e.0 += 1;
        e.1 += wait;
    }

    // Every key's count and minutes, by key, or most minutes first (`by_wait`).
    #[must_use]
    pub fn table(&self, by_wait: bool) -> String {
        let mut rows: Vec<_> = self.0.iter().collect();
        if by_wait {
            rows.sort_by(|x, y| y.1 .1.total_cmp(&x.1 .1));
        }
        let mut out = String::new();
        for (k, (n, w)) in rows {
            let _ = writeln!(out, "{n:>6} {:>6.0} min  {}", w / 60.0, k.join(" | "));
        }
        out
    }

    // The count and seconds of the keys `pick` takes.
    #[must_use]
    pub fn sum(&self, pick: impl Fn(&[String]) -> bool) -> (usize, f64) {
        self.0
            .iter()
            .filter(|(k, _)| pick(k))
            .fold((0, 0.0), |(n, w), (_, (m, v))| (n + m, w + v))
    }
}

// Every `*.jsonl` directly in the events directory last written since `since`, its text.
fn logs(events: &Path, since: f64) -> Vec<String> {
    let mut paths: Vec<PathBuf> = std::fs::read_dir(events)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|x| x == "jsonl"))
        .filter(|p| {
            std::fs::metadata(p)
                .and_then(|m| m.modified())
                .ok()
                .and_then(|m| m.duration_since(std::time::UNIX_EPOCH).ok())
                .is_some_and(|m| m.as_secs_f64() >= since)
        })
        .collect();
    paths.sort();
    paths
        .iter()
        .map(|p| std::fs::read_to_string(p).unwrap_or_default())
        .collect()
}

fn usage(why: &str) -> Reply {
    reply(
        String::new(),
        format!("{USAGE}l7r-gate measure slot-tell: error: {why}\n"),
        2,
    )
}

// `l7r-gate measure slot-tell ...`, `now` the window's end where no `--to` is given.
#[must_use]
pub fn cli(args: &[String], now: f64) -> Reply {
    let specs = [
        Spec::value("--common"),
        Spec::value("--from"),
        Spec::value("--to"),
        Spec::flag("--replay"),
    ];
    let p = match parse(args, &specs) {
        Ok(p) => p,
        Err(why) => return usage(&why),
    };
    let at = |name: &str| (!p.text(name, "").is_empty()).then(|| epoch_iso(p.text(name, "")));
    let to = at("--to").unwrap_or(now);
    let from = at("--from").unwrap_or(to - DAY);
    if from <= 0.0 || to <= from {
        return usage("--from and --to take ISO UTC stamps, --from the earlier");
    }
    let common = PathBuf::from(p.text("--common", ""));
    let events = common.join("l7r-events");
    if !events.is_dir() {
        return usage(&format!(
            "--common {}: no l7r-events directory",
            common.display()
        ));
    }
    let trees = read(&logs(&events, from - DAY), (from, to));
    let mut out = join::report(&trees, (from, to));
    if p.on("--replay") {
        out += &replay::report(&trees, from, &replay::Git::new(&common));
    }
    reply(out, String::new(), 0)
}

#[cfg(test)]
mod tests;
