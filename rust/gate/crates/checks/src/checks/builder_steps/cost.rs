// What each step of a builder took in a day, from the event logs' `Phase` lines, the builders' calls of the other commands they are told of
// and the sampler's memory by tree, against what its row states. An author's figure is given before the step has run, so it is read
// against the real one every day.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::io::{BufRead as _, BufReader};
use std::path::{Path, PathBuf};

use l7r_lane_facts::machine_load;
use l7r_os::iso::{parse, utc};
use l7r_text::names::LANE_DIR;
use serde_json::{json, Value};

use super::list::{commands, memory_stated, minutes, name, waited};

// The commands whose steps are a builder's.
pub(in crate::checks) const MAKES: [&str; 2] = ["builder-checks", "builder-done"];
// The `src` of the lines that tell how a carry-over went (`rust/gate/crates/land_carry/src/carry/overlap.rs`): records of an apply, no step of
// a builder, though they stand under its command and with a step's name.
// PROCESS: BUILDER_STEP_WEIGHED.day_told
const RECORDS: &str = "overlap";
// How long the compiler cache's server lived, no step: it runs beside the others. And the checks a hand-in runs, each inside the step that
// asked for it, whose time holds it already. The walk of the four-hourly look leaves out the same two (`rust/gate/crates/pace/src/pace/walk.rs`).
// PROCESS: BUILDER_STEP_WEIGHED.day_told
const SERVER: &str = "builder-checks:shared-build";
const INSIDE: &str = "builder-done:check:";
// A step is told of past this many times its stated minutes a day.
// PROCESS: BUILDER_STEP_WEIGHED.day_told
const PAST: f64 = 2.0;
// And only where it is over by this many minutes: a second stated and three taken is no cost.
// PROCESS: BUILDER_STEP_WEIGHED.day_told
// PROCESS: GUESS
const OVER_MIN: f64 = 5.0;
// The same for the gigabyte-minutes its builders' trees held meanwhile.
// PROCESS: BUILDER_STEP_WEIGHED.day_told
// PROCESS: GUESS
const OVER_GB_MIN: f64 = 5.0;
// The seconds between two of the sampler's lines.
// PROCESS: NONE (the sampler's own interval, read here)
const SAMPLED_S: f64 = 10.0;
// Where the days told are kept, in the lane's directory.
const TOLD: &str = "builder-steps-cost.jsonl";

#[derive(Debug, Default, Clone, PartialEq)]
pub(super) struct Took {
    pub min: f64,
    pub gb_min: f64,
    pub times: usize,
}

impl Took {
    fn add(&mut self, from: f64, to: f64, gb_min: f64) {
        self.min += (to - from).max(0.0) / 60.0;
        self.gb_min += gb_min;
        self.times += 1;
    }
}

// The git common directory, where every tree's logs stand.
//
// # Errors
//
// A root in no git repository.
pub(super) fn common(root: &Path) -> Result<PathBuf, String> {
    l7r_gate_core::codeid::common_git_dir(root)
        .ok_or_else(|| format!("{} is in no git repository\n", root.display()))
}

// The lines that `keeps` holds of, in each file of `dir` whose name `takes` and which was last written in or after `day`, each with its
// file's name.
fn lines(
    dir: &Path,
    day: &str,
    takes: &dyn Fn(&str) -> bool,
    keeps: &dyn Fn(&str) -> bool,
) -> Vec<(String, Value)> {
    let from = at(&format!("{day}T00:00:00Z"));
    let mut out = Vec::new();
    for e in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        let file = e.file_name().to_string_lossy().into_owned();
        let written = e
            .metadata()
            .ok()
            .and_then(|m| m.modified().ok())
            .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok());
        if !takes(&file) || written.is_none_or(|w| w.as_secs_f64() < from) {
            continue;
        }
        let Ok(opened) = std::fs::File::open(e.path()) else {
            continue;
        };
        for line in BufReader::new(opened).split(b'\n').map_while(Result::ok) {
            let text = String::from_utf8_lossy(&line);
            if keeps(&text) {
                out.extend(serde_json::from_str(&text).ok().map(|v| (file.clone(), v)));
            }
        }
    }
    out
}

// A stamp's seconds; 0 where it is none.
fn at(stamp: &str) -> f64 {
    parse(stamp).unwrap_or_default()
}

// The bytes each task's tree held, by the second sampled.
fn memory(common: &Path, day: &str) -> BTreeMap<i64, Value> {
    let samples = lines(
        &common.join("l7r-events/samples"),
        day,
        &|f| f.starts_with("mem-samples"),
        &|t| t.contains(day),
    );
    samples
        .into_iter()
        .map(|(_, v)| {
            (
                whole(at(v["utc"].as_str().unwrap_or_default())),
                v["tree_pss"].clone(),
            )
        })
        .collect()
}

#[expect(clippy::cast_possible_truncation, reason = "a time in seconds")]
fn whole(s: f64) -> i64 {
    s as i64
}

// Each step's time in `day` over every builder: a `Phase` line of the two commands keyed `<make target>:<step>`, a call of another
// command of `told` keyed `make <target>`. A line of [`RECORDS`], [`SERVER`] or [`INSIDE`] is none. A span ending in the day is the day's.
pub(super) fn day(common: &Path, day: &str, told: &BTreeSet<String>) -> BTreeMap<String, Took> {
    let held = memory(common, day);
    let ends = [format!("\"t1\":\"{day}"), format!("\"t\":\"{day}")];
    let keeps = |t: &str| {
        ends.iter().any(|e| t.contains(e))
            && ["\"Phase\"", "\"PostToolUse", "\"BgEnd\""]
                .iter()
                .any(|e| t.contains(e))
            && t.contains("\"make\":\"")
    };
    let read = lines(
        &common.join("l7r-events"),
        day,
        &|f| f.ends_with(".jsonl"),
        &keeps,
    );
    let mut out: BTreeMap<String, Took> = BTreeMap::new();
    let mut trees: BTreeMap<&str, BTreeSet<String>> = BTreeMap::new();
    for (file, v) in &read {
        if v["ev"] != "Phase" || !MAKES.contains(&text(v, "make")) || v["src"] == RECORDS {
            continue;
        }
        let step = format!("{}:{}", text(v, "make"), text(v, "step"));
        if step == SERVER || step.starts_with(INSIDE) {
            continue;
        }
        let tree = format!(
            "{} {}",
            file.split('-').next().unwrap_or_default(),
            text(v, "task")
        );
        let (from, to) = (at(text(v, "t0")), at(text(v, "t1")));
        out.entry(step)
            .or_default()
            .add(from, to, held_by(&held, &tree, from, to));
        trees.entry(text(v, "sid")).or_default().insert(tree);
    }
    let calls: Vec<&Value> = read.iter().map(|(_, v)| v).collect();
    for (target, sid, from, to) in called(&calls, told) {
        // a session that held several trees names none of them for a call
        let tree = trees.get(sid).filter(|t| t.len() == 1);
        let gb = tree
            .and_then(BTreeSet::first)
            .map_or(0.0, |t| held_by(&held, t, from, to));
        out.entry(format!("make {target}"))
            .or_default()
            .add(from, to, gb);
    }
    out
}

fn text<'a>(v: &'a Value, field: &str) -> &'a str {
    v[field].as_str().unwrap_or_default()
}

// The gigabyte-minutes `tree` held from `from` to `to`.
fn held_by(held: &BTreeMap<i64, Value>, tree: &str, from: f64, to: f64) -> f64 {
    let span = held.range(whole(from)..=whole(to).max(whole(from)));
    let bytes: f64 = span.filter_map(|(_, trees)| trees[tree].as_f64()).sum();
    bytes / 1e9 * SAMPLED_S / 60.0
}

// The builders' calls of the commands `told`: each its target, its session and when it began and ended. A builder is known by having
// called one of `MAKES`; a call moved to the background ends when its own end was written, not when it was moved.
fn called<'a>(lines: &[&'a Value], told: &BTreeSet<String>) -> Vec<(&'a str, &'a str, f64, f64)> {
    let calls = || {
        lines
            .iter()
            .filter(|v| text(v, "ev").starts_with("PostToolUse"))
    };
    let who = |v: &'a Value| (text(v, "sid"), text(v, "by"));
    let builders: BTreeSet<_> = calls()
        .filter(|v| MAKES.contains(&text(v, "make")))
        .map(|v| who(v))
        .collect();
    let moved: BTreeMap<&str, &Value> = lines
        .iter()
        .filter(|v| v["ev"] == "BgEnd")
        .map(|v| (text(v, "id"), *v))
        .collect();
    calls()
        .filter(|v| told.contains(text(v, "make")) && builders.contains(&who(v)))
        .map(|v| {
            let to = at(text(v, "t"));
            let from = to - v["ms"].as_f64().unwrap_or_default() / 1000.0;
            let (from, to) = moved
                .get(text(v, "id"))
                .map_or((from, to), |b| (at(text(b, "t0")), at(text(b, "t"))));
            (text(v, "make"), text(v, "sid"), from, to)
        })
        .collect()
}

// The log's names for a row's step.
fn logged(row: &Value) -> Vec<&str> {
    row["logged"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .collect()
}

// What a row's step took: its log names' times together.
fn of(row: &Value, took: &BTreeMap<String, Took>) -> Took {
    logged(row)
        .iter()
        .filter_map(|l| took.get(*l))
        .fold(Took::default(), |a, t| Took {
            min: a.min + t.min,
            gb_min: a.gb_min + t.gb_min,
            times: a.times + t.times,
        })
}

// The names the log holds that no row claims.
fn unlisted<'a>(rows: &[Value], took: &'a BTreeMap<String, Took>) -> Vec<&'a str> {
    let claimed: BTreeSet<&str> = rows.iter().flat_map(logged).collect();
    took.keys()
        .map(String::as_str)
        .filter(|k| !claimed.contains(k))
        .collect()
}

// Every step with its time, the longest first.
pub(super) fn table(rows: &[Value], took: &BTreeMap<String, Took>) -> String {
    let mut each: Vec<(f64, String)> = rows
        .iter()
        .filter(|r| !logged(r).is_empty())
        .map(|r| {
            let t = of(r, took);
            (
                t.min,
                format!(
                    "{:>9.1} min {:>9.1} stated {:>9.1} GB-min {:>9.1} stated {:>6} times  {:<12}  {}\n",
                    t.min,
                    minutes(r),
                    t.gb_min,
memory_stated(r),
                    t.times,
                    waited(r),
                    name(r)
                ),
            )
        })
        .collect();
    each.extend(unlisted(rows, took).into_iter().map(|k| {
        let t = &took[k];
        (
            t.min,
            format!(
                "{:>9.1} min  unlisted {:>9.1} GB-min {:>6} times  {k}\n",
                t.min, t.gb_min, t.times
            ),
        )
    }));
    each.sort_by(|a, b| b.0.total_cmp(&a.0));
    each.into_iter().map(|(_, l)| l).collect()
}

// How busy the machine was on `day` beside the day before, for minutes that a busier one makes longer.
pub(super) fn busy(common: &Path, day: &str) -> String {
    let from = at(&format!("{day}T00:00:00Z"));
    machine_load::beside(common, (from - 86_400.0, from), (from, from + 86_400.0))
}

// What the coordinating session is told of a day; None where no step cost far more than its row says and the log holds no step without a
// row that is worth naming.
fn said(rows: &[Value], took: &BTreeMap<String, Took>, day: &str) -> Option<String> {
    let mut over: Vec<(f64, String)> = rows
        .iter()
        .filter_map(|r| {
            let real = of(r, took);
            let (min, gb) = (minutes(r), memory_stated(r));
            let mut past = Vec::new();
            if real.min > min * PAST && real.min - min > OVER_MIN {
                past.push(format!("{:.0} min, stated {min:.0}", real.min));
            }
            if real.gb_min > gb * PAST && real.gb_min - gb > OVER_GB_MIN {
                past.push(format!("{:.0} GB-min, stated {gb:.0}", real.gb_min));
            }
            let line = format!("{:?} ({}) took {}", name(r), waited(r), past.join(" and "));
            (!past.is_empty()).then_some((real.min - min, line))
        })
        .collect();
    over.sort_by(|a, b| b.0.total_cmp(&a.0));
    let mut parts: Vec<String> = over.into_iter().map(|(_, l)| l).collect();
    // a command a builder is told of is named only once it costs something: most are run seldom and end at once
    let mut new = unlisted(rows, took);
    new.retain(|k| !k.starts_with("make ") || took[*k].min > OVER_MIN);
    if !new.is_empty() {
        parts.push(format!(
            "the log holds steps no row names: {}",
            new.join(", ")
        ));
    }
    let mut line = format!("lane: builders' steps on {day} past twice their stated minutes or memory (rust/gate/crates/checks/builder-steps.json): ");
    let _ = write!(line, "{} - for each, make it cheap, move it to promotion or validation, or take it out (a parallel step's minutes hold no builder back: weigh its memory, processor time and tokens); every step: make builder-steps-cost DAY={day}", parts.join("; "));
    (!parts.is_empty()).then_some(line)
}

// The day before `now`, told once: its costs kept, and an owed line of the lane, which wakes the session, where a step is over or has no
// row.
//
// # Errors
//
// A log or the lane's directory that cannot be written.
pub(super) fn tell(root: &Path, rows: &[Value], now: &str) -> Result<String, String> {
    let common = common(root)?;
    let day_ago = utc(whole(at(now)).unsigned_abs().saturating_sub(86_400));
    let before = day_ago.get(..10).unwrap_or_default();
    let dir = common.join(LANE_DIR);
    let kept = dir.join(TOLD);
    let past = std::fs::read_to_string(&kept).unwrap_or_default();
    if past
        .lines()
        .any(|l| l.contains(&format!("\"day\":\"{before}\"")))
    {
        return Ok(String::new());
    }
    let took = day(&common, before, &commands(rows));
    let line = said(rows, &took, before);
    // read only where something is told: two days' samples take a second
    let line = line.map(|l| format!("{l}. {}", busy(&common, before)));
    if let Some(line) = &line {
        l7r_lane::lane_log::write::append(
            &common,
            now,
            "owed",
            &json!({"tier": "check", "why": "builder-steps", "day": before, "line": line}),
        )?;
    }
    let mins: BTreeMap<&String, f64> = took
        .iter()
        .map(|(k, t)| (k, (t.min * 10.0).round() / 10.0))
        .collect();
    let row = json!({"day": before, "told": line.is_some(), "minutes": mins});
    std::fs::create_dir_all(dir)
        .and_then(|()| std::fs::write(&kept, format!("{past}{row}\n")))
        .map_err(|e| format!("{}: {e}", kept.display()))?;
    Ok(line.map_or_else(String::new, |l| l + "\n"))
}
