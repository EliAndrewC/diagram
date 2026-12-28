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

use super::list::{commands, memory_stated, minutes, name, runs, waited, words};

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
// A step is told of past this many times what its row states a run.
// PROCESS: BUILDER_STEP_WEIGHED.day_told
const PAST: f64 = 2.0;
// And only where the day's runs are over by this many minutes together: a second stated and three taken is no cost.
// PROCESS: BUILDER_STEP_WEIGHED.day_told
// PROCESS: GUESS
const OVER_MIN: f64 = 5.0;
// The same for the gigabyte-minutes its builders' trees held meanwhile.
// PROCESS: BUILDER_STEP_WEIGHED.day_told
// PROCESS: GUESS
const OVER_GB_MIN: f64 = 5.0;
// A step no dearer a run that was run more often is told of once, where it is over its stated minutes of a day by this many.
// PROCESS: BUILDER_STEP_WEIGHED.day_told
// PROCESS: GUESS
const OFTEN_MIN: f64 = 60.0;
// A builder's call, whose line does not say what it slept as a step's does (`asleep`, GATE_TIME_ATTRIBUTED.suspend_told), is taken to have
// slept where the sampler wrote nothing for this many seconds and no step ended meanwhile, but for `WOKE_S` at either side: a
// busy machine's sampler was up to 322 s late (2026-12-24), and steps went on ending while it was stopped (2026-12-26, 10:28Z).
// PROCESS: BUILDER_STEP_WEIGHED.day_told
// PROCESS: GUESS
const SLEPT_S: i64 = 300;
// PROCESS: BUILDER_STEP_WEIGHED.day_told
// PROCESS: GUESS
const WOKE_S: f64 = 30.0;
// The seconds between two of the sampler's lines.
// PROCESS: NONE (the sampler's own interval, read here)
const SAMPLED_S: f64 = 10.0;
// How many days running a step is told of before the audit calls it left (`docs/process/audits/builder-steps.md`).
// PROCESS: BUILDER_STEP_WEIGHED.day_told
// PROCESS: GUESS
const RUNNING: usize = 3;
// Where the days told are kept, in the lane's directory.
const TOLD: &str = "builder-steps-cost.jsonl";

#[derive(Debug, Default, Clone, PartialEq)]
pub(super) struct Took {
    pub min: f64,
    pub gb_min: f64,
    pub times: usize,
}

impl Took {
    fn add(&mut self, seconds: f64, gb_min: f64) {
        self.min += seconds.max(0.0) / 60.0;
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

// The stretches in which the machine slept, by the seconds `sampled` and those in which a step or a call ended (`ends`).
// PROCESS: BUILDER_STEP_WEIGHED.day_told
fn slept(sampled: &BTreeMap<i64, Value>, ends: &[f64]) -> Vec<(f64, f64)> {
    let pairs = sampled.keys().zip(sampled.keys().skip(1));
    pairs
        .filter(|(a, b)| *b - *a > SLEPT_S)
        .map(|(a, b)| (seconds(*a), seconds(*b)))
        .filter(|(a, b)| !ends.iter().any(|e| *e > a + WOKE_S && *e < b - WOKE_S))
        .collect()
}

#[expect(clippy::cast_precision_loss, reason = "a time in seconds")]
fn seconds(s: i64) -> f64 {
    s as f64
}

// The seconds from `from` to `to` that the machine was awake.
fn awake(slept: &[(f64, f64)], from: f64, to: f64) -> f64 {
    let lost: f64 = slept
        .iter()
        .map(|(a, b)| (to.min(*b) - from.max(*a)).max(0.0))
        .sum();
    to - from - lost
}

// Each step's time in `day` over every builder: a `Phase` line of the two commands keyed `<make target>:<step>`, a call of another
// command of `told` keyed `make <target>`. A line of [`RECORDS`], [`SERVER`] or [`INSIDE`] is none. A span ending in the day is the day's,
// without what the machine slept of it.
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
    let ended = |v: &Value| at(text(v, "t1")).max(at(text(v, "t")));
    let ended: Vec<f64> = read.iter().map(|(_, v)| ended(v)).collect();
    let slept = slept(&held, &ended);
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
        let asleep = v["asleep"].as_f64().unwrap_or_default();
        out.entry(step)
            .or_default()
            .add(to - from - asleep, held_by(&held, &tree, from, to));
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
            .add(awake(&slept, from, to), gb);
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

// Whether `part`'s lines lie inside those of another of a row's `names`: `builder-done:tick:stage` inside `builder-done:tick`.
// PROCESS: BUILDER_STEP_WEIGHED.day_told
fn inside(part: &str, names: &[&str]) -> bool {
    let whole = |n: &&str| part.strip_prefix(*n).is_some_and(|r| r.starts_with(':'));
    names.iter().any(whole)
}

// What a row's step took: its log names' times together, a part inside another of them not added to it. Its runs are the lines of the first name alone, the step's own: the others are
// parts of it, and one more short part would make every run look cheaper.
fn of(row: &Value, took: &BTreeMap<String, Took>) -> Took {
    let names = logged(row);
    let own = names.first().and_then(|l| took.get(*l));
    let apart = names.iter().filter(|l| !inside(l, &names));
    let parts = apart.filter_map(|l| took.get(*l));
    parts.fold(
        Took {
            times: own.map_or(0, |t| t.times),
            ..Took::default()
        },
        |a, t| Took {
            min: a.min + t.min,
            gb_min: a.gb_min + t.gb_min,
            times: a.times,
        },
    )
}

// What `t`'s runs would take at the `stated` figure of a day, spread over the runs its row states: the figure itself where it states none.
// PROCESS: BUILDER_STEP_WEIGHED.day_told
fn due(row: &Value, stated: f64, t: &Took) -> f64 {
    let of_day = runs(row);
    if of_day > 0.0 {
        stated / of_day * times(t)
    } else {
        stated
    }
}

// The runs counted, one at least, so that a step whose own line is gone while its parts go on is told of.
#[expect(clippy::cast_precision_loss, reason = "a day's runs")]
fn times(t: &Took) -> f64 {
    t.times.max(1) as f64
}

// The names the log holds that no row claims.
fn unlisted<'a>(rows: &[Value], took: &'a BTreeMap<String, Took>) -> Vec<&'a str> {
    let claimed: BTreeSet<&str> = rows.iter().flat_map(logged).collect();
    took.keys()
        .map(String::as_str)
        .filter(|k| !claimed.contains(k))
        .collect()
}

// Whether `logged` is a reading: a command a row's page names that one builder in many runs, a measuring one, so that it is no step all pay
// for.
// PROCESS: BUILDER_STEP_WEIGHED.day_told
fn reading(rows: &[Value], logged: &str) -> bool {
    let command = logged.strip_prefix("make ");
    command.is_some_and(|c| rows.iter().any(|r| words(r, "readings").contains(c)))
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
                    "{:>9.1} min {:>9.1} stated {:>9.1} GB-min {:>9.1} stated {:>6} runs {:>8.2} s a run {:>8.2} stated  {:<12}  {}\n",
                    t.min,
                    minutes(r),
                    t.gb_min,
                    memory_of(r),
                    t.times,
                    t.min * 60.0 / times(&t),
                    due(r, minutes(r), &t) * 60.0 / times(&t),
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
                "{:>9.1} min  {} {:>9.1} GB-min {:>6} runs  {k}\n",
                t.min,
                if reading(rows, k) {
                    "a reading"
                } else {
                    "unlisted"
                },
                t.gb_min,
                t.times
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

// The gigabyte-minutes a day that `r`'s are held against: what it states, or for a step its reader refused, which may not state more than it
// did while it runs on, those it says were measured. A 0 left standing there would have it told of on every busy day.
// PROCESS: BUILDER_STEP_WEIGHED.day_told
fn memory_of(r: &Value) -> f64 {
    let measured = r["gb_min_measured"].as_f64();
    let refused = r["judged"]["verdict"] == "refuse";
    measured.filter(|_| refused).unwrap_or(memory_stated(r))
}

// What is said of a step dearer a run than its row states, in minutes or in memory.
// PROCESS: BUILDER_STEP_WEIGHED.day_told
fn dearer(r: &Value, t: &Took) -> Option<String> {
    let far = |real: f64, stated: f64, over: f64| {
        let due = due(r, stated, t);
        (real > due * PAST && real - due > over).then(|| (real / times(t), due / times(t)))
    };
    let mut past = Vec::new();
    if let Some((real, due)) = far(t.min, minutes(r), OVER_MIN) {
        let (real, due) = (real * 60.0, due * 60.0);
        past.push(format!(
            "{real:.1} s a run, stated {due:.1} ({:.0} min over {} runs)",
            t.min, t.times
        ));
    }
    if let Some((real, due)) = far(t.gb_min, memory_of(r), OVER_GB_MIN) {
        past.push(format!(
            "{real:.3} GB-min a run, stated {due:.3} ({:.0} GB-min over {} runs)",
            t.gb_min, t.times
        ));
    }
    (!past.is_empty()).then(|| format!("{:?} ({}) took {}", name(r), waited(r), past.join(" and ")))
}

// The steps no dearer a run that took far more than their stated minutes because they ran more often, each with its minutes. One said
// before, `said` holding its minutes then, is not said again until they are past `PAST` times those.
// PROCESS: BUILDER_STEP_WEIGHED.day_told
fn oftener<'a>(
    rows: &'a [Value],
    took: &BTreeMap<String, Took>,
    said: &BTreeMap<String, f64>,
) -> Vec<(&'a Value, Took)> {
    let known = |r: &Value, t: &Took| said.get(name(r)).is_some_and(|m| t.min <= m * PAST);
    let each = rows.iter().map(|r| (r, of(r, took)));
    each.filter(|(r, t)| {
        let (min, stated) = (t.min, minutes(r));
        min > stated * PAST && min - stated > OFTEN_MIN && dearer(r, t).is_none() && !known(r, t)
    })
    .collect()
}

// Each step dearer a run than its row states, by name, with what is said of it: the furthest over first.
fn dear<'a>(rows: &'a [Value], took: &BTreeMap<String, Took>) -> Vec<(&'a str, String)> {
    let mut over: Vec<(f64, &str, String)> = rows
        .iter()
        .map(|r| (r, of(r, took)))
        .filter_map(|(r, t)| Some((t.min - due(r, minutes(r), &t), name(r), dearer(r, &t)?)))
        .collect();
    over.sort_by(|a, b| b.0.total_cmp(&a.0));
    over.into_iter()
        .map(|(_, step, said)| (step, said))
        .collect()
}

// The steps no row names that are worth naming: a command a builder is told of only once it costs something, most being run seldom and
// ending at once, and never a reading.
fn unnamed<'a>(rows: &[Value], took: &'a BTreeMap<String, Took>) -> Vec<&'a str> {
    let mut new = unlisted(rows, took);
    new.retain(|k| !k.starts_with("make ") || (took[*k].min > OVER_MIN && !reading(rows, k)));
    new
}

// What the coordinating session is told of a day; None where no step cost far more a run than its row says, none that ran more often is new,
// and the log holds no step without a row that is worth naming.
fn said(
    dear: &[(&str, String)],
    often: &[(&Value, Took)],
    unnamed: &[&str],
    day: &str,
) -> Option<String> {
    let mut parts: Vec<String> = dear.iter().map(|(_, l)| l.clone()).collect();
    if !often.is_empty() {
        let each = often.iter().map(|(r, t)| {
            let (min, stated, over) = (t.min, minutes(r), runs(r));
            let of = format!("{:?} ({})", name(r), waited(r));
            format!(
                "{of} {min:.0} min over {} runs, stated {stated:.0} over {over:.0}",
                t.times
            )
        });
        let each: Vec<String> = each.collect();
        parts.push(format!(
            "no dearer a run but run more often, said once: {}",
            each.join(", ")
        ));
    }
    if !unnamed.is_empty() {
        parts.push(format!(
            "the log holds steps no row names: {}",
            unnamed.join(", ")
        ));
    }
    let mut line = format!("lane: builders' steps on {day} past twice their stated minutes or memory a run (rust/gate/crates/checks/builder-steps.json): ");
    let _ = write!(line, "{} - for each, make it cheap, move it to promotion or validation, or take it out (a parallel step's minutes hold no builder back: weigh its memory, processor time and tokens); every step: make builder-steps-cost DAY={day}", parts.join("; "));
    (!parts.is_empty()).then_some(line)
}

// The days told, oldest first.
fn days(past: &str) -> impl DoubleEndedIterator<Item = Value> + '_ {
    past.lines().filter_map(|l| serde_json::from_str(l).ok())
}

// What the last days' tellings came to, for the looks at this rule: the steps told of as dearer on each of the last `RUNNING` days told, the
// steps with no row on the last, and the days told since the telling compares runs.
// PROCESS: BUILDER_STEP_WEIGHED.day_told
pub(super) fn lately(common: &Path) -> String {
    let past = std::fs::read_to_string(common.join(LANE_DIR).join(TOLD)).unwrap_or_default();
    let told: Vec<Value> = days(&past).filter(|d| d["dear"].is_array()).collect();
    let last: Vec<BTreeSet<String>> = told
        .iter()
        .rev()
        .take(RUNNING)
        .map(|d| words(d, "dear"))
        .collect();
    let each = last.first().filter(|_| last.len() == RUNNING);
    let running: Vec<&str> = each
        .into_iter()
        .flatten()
        .filter(|s| last.iter().all(|d| d.contains(*s)))
        .map(String::as_str)
        .collect();
    let unnamed = told.last().map_or(0, |d| words(d, "unnamed").len());
    format!(
        "RUNNING {} step(s) dearer a run on each of the last {RUNNING} days told: {}\nUNNAMED {unnamed} step(s) with no row on the last\nTOLD {} day(s) compared by the run\n",
        running.len(),
        running.join(", "),
        told.len()
    )
}

// The minutes at which each step was last said to run more often, by the days told.
fn said_often(past: &str) -> BTreeMap<String, f64> {
    let each = days(past).flat_map(|d| d["often"].as_object().cloned().unwrap_or_default());
    each.filter_map(|(step, m)| Some((step, m.as_f64()?)))
        .collect()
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
    let often = oftener(rows, &took, &said_often(&past));
    let (dear, unnamed) = (dear(rows, &took), unnamed(rows, &took));
    let line = said(&dear, &often, &unnamed, before);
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
    let more: BTreeMap<&str, f64> = often.iter().map(|(r, t)| (name(r), t.min)).collect();
    let row = json!({"day": before, "told": line.is_some(), "minutes": mins, "often": more, "dear": dear.iter().map(|(step, _)| step).collect::<Vec<_>>(), "unnamed": unnamed});
    std::fs::create_dir_all(dir)
        .and_then(|()| std::fs::write(&kept, format!("{past}{row}\n")))
        .map_err(|e| format!("{}: {e}", kept.display()))?;
    Ok(line.map_or_else(String::new, |l| l + "\n"))
}
