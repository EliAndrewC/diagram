// `make task-time-turns-and-tokens [SINCE=24h|<N>h|last|<ISO>] [UNTIL=<ISO>]`: what the tasks done on `develop` in a window took, and
// what used the week. A sibling of `make task-time`, which reports time alone. Time comes first, then tokens, then turns: the order of
// how much each matters to the reader of the report.
//
// TIME, TURNS AND TOKENS ARE READ FROM THE USAGE LOG ALONE ([`super`]), never a transcript: what the log lacks is named, with the
// command that fills it in.
//
// THE FIRST TABLE says what held the median task up and what ran beside it ([`held`]); with `--task` that table of one task is all there is.
// Tasks are ranked by the minutes that held them up: the time one lay idle is in a column of its own.
//
// A TASK'S FIGURES ARE ITS WHOLE, whenever it was spent: its last line without `after` and the `after` lines that follow. Its minutes
// are those lines' own, so the time between a hand-in and its close-out is in none. A repair or a fix round that names the task in its
// `for` has a row of its own, its tokens counted once; the percentile tasks are picked among the tasks alone.
//
// WORK UNDER TWO LINES IS COUNTED ONCE ([`once`]): a line holds every transcript that names one of its tasks, so a task briefed alone and
// in a bundle is in both lines. Of lines that share a task the one with the most tokens stands, its row naming the others' tasks; what
// only a line left out held is in no row.
//
// EACH TASK'S MEMORY, its tree's peak and mean PSS from the sampler's samples, is the first table's last two columns and a section of
// its percentiles over the window's tasks ([`memory`]).
//
// THE LAST TABLE IS THE WINDOW'S OWN, by the hour: every token spent in it, a task's or not ([`super::sources`]).

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use l7r_gate_core::change_kind;
use l7r_gate_core::record::args::{parse_with, Spec};
use l7r_gate_core::scatter;
use l7r_records::features::tasks::id_key;
use serde_json::{Map, Value};

use super::super::events::{fixed, ts};
use super::super::reply;
use super::super::shared::{asked, iso_of, since_of, ticked};
use super::after::QUIET_S;
use super::read::number;
use super::sources::{self, hour_of, Counts, HOUR, NAMES};
use super::{log, secs, utc_of};
use crate::Reply;

pub mod busy_spend;
mod hand_ins;
mod held;
mod memory;
pub mod rate;
pub mod spend;
pub mod throttle_spend;
pub mod token_spend;

type Row = Map<String, Value>;

// The list prices of a million tokens in dollars: fresh, 5-minute cache write, 1-hour write, cache read, output. From
// https://platform.claude.com/docs/en/about-claude/pricing . Haiku 5.5's is that of a prompt up to 100,000 tokens.
// PROCESS: GM_ESCALATIONS_FILTERED.complaint_proved
// no setting: each row is one model's published price, keyed by its name, and nothing picks a model here
const PRICES: [(&str, [f64; 5]); 7] = [
    (BASE, [4.0, 5.0, 8.0, 0.2, 20.0]),
    ("claude-opus-5-6", [4.0, 5.0, 8.0, 0.2, 20.0]),
    ("claude-sonnet-5-6", [2.0, 2.5, 4.0, 0.1, 10.0]),
    ("claude-sonnet-5-5", [2.0, 2.5, 4.0, 0.1, 10.0]),
    ("claude-haiku-5-5", [0.1, 0.125, 0.2, 0.01, 0.5]),
    ("claude-fable-5-2", [8.0, 10.0, 16.0, 0.2, 40.0]),
    ("claude-fable-5-1", [10.0, 12.5, 20.0, 0.25, 50.0]),
];
// The model whose fresh token weighs 1, and whose prices a model with none listed takes, named where it does.
// no setting: the unit the prices above are weighed in, which a move would change in every recorded figure
const BASE: &str = "claude-opus-5-5";

// The category [`super::parts`] books a compile to.
const COMPILE: &str = "compile";
// The two of the time a task lay idle.
const UNATTRIBUTED: &str = "unattributed";
const IDLE: [&str; 2] = [UNATTRIBUTED, super::parts::BETWEEN];
// What fills in what the log lacks.
const FILL: &str = "`make usage-fill` fills in those whose transcripts still stand";

// A sum of one line or several.
#[derive(Debug, Clone, Default)]
struct Sum {
    minutes: f64,
    turns: i64,
    tokens: i64,
    builds: i64,
    // Minutes by category, `unattributed` among them.
    by: BTreeMap<String, f64>,
    // Turns and tokens by what a turn was for.
    activity: BTreeMap<String, (i64, i64)>,
    // By agent and model: minutes, then turns, fresh, cache written, cache read and output.
    agents: BTreeMap<(String, String), (f64, [i64; 5])>,
    held: held::Rows,
}

// What the log holds of a line's work.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Known {
    // Nothing: its transcripts were not found.
    None,
    // Turns and tokens alone: the log's oldest lines hold no `parts`.
    Totals,
    Whole,
}

// One task, or one repair or fix round: its name, its kind, what it mended, and its sum - and its tree's memory where a sample
// names its holder, `key` (`<feature> <tasks>`, as a pool tree's holder reads; [`memory`]).
#[derive(Debug, Clone)]
struct Task {
    name: String,
    key: String,
    mem: Option<memory::Mem>,
    kind: String,
    mends: Vec<String>,
    known: Known,
    sum: Sum,
}

fn int(v: &Value) -> i64 {
    v.as_i64().unwrap_or(0)
}

fn text<'a>(row: &'a Row, key: &str) -> &'a str {
    row.get(key).and_then(Value::as_str).unwrap_or_default()
}

fn list(row: &Row, key: &str) -> Vec<String> {
    let each = row.get(key).and_then(Value::as_array);
    let each = each.into_iter().flatten().filter_map(Value::as_str);
    each.map(str::to_owned).collect()
}

fn known(row: &Row) -> Known {
    if row.get("parts").is_some_and(Value::is_array) {
        Known::Whole
    } else if row.get("turns").is_some_and(Value::is_number) {
        Known::Totals
    } else {
        Known::None
    }
}

impl Sum {
    // The minutes the task lay idle.
    fn idle(&self) -> f64 {
        IDLE.iter().filter_map(|c| self.by.get(*c)).sum()
    }

    // The minutes that held the task up: all but those.
    fn at_work(&self) -> f64 {
        self.minutes - self.idle()
    }

    fn line(&mut self, row: &Row) {
        let get = |k: &str| row.get(k).unwrap_or(&Value::Null);
        let map = |v: &Value| v.as_object().cloned().unwrap_or_default();
        self.turns += int(get("turns"));
        self.tokens += int(&get("tokens")["total"]);
        self.builds += int(get("builds"));
        let clock = get("minutes");
        self.minutes += clock["wall"].as_f64().unwrap_or(0.0);
        let idle = (UNATTRIBUTED.to_owned(), clock["unattributed"].clone());
        for (cat, min) in map(&clock["by"]).into_iter().chain([idle]) {
            *self.by.entry(cat).or_default() += min.as_f64().unwrap_or(0.0);
        }
        held::add(&mut self.held, get("held"));
        for (class, c) in map(get("activity")) {
            let e = self.activity.entry(class).or_default();
            *e = (e.0 + int(&c["turns"]), e.1 + int(&c["tokens"]["total"]));
        }
        for p in get("parts").as_array().into_iter().flatten() {
            let of = |k: &str| p[k].as_str().unwrap_or_default().to_owned();
            let e = self.agents.entry((of("agent"), of("model"))).or_default();
            e.0 += p["minutes"].as_f64().unwrap_or(0.0);
            let kinds = ["fresh", "cache_write", "cache_read", "output"];
            let each = [&p["turns"]].into_iter();
            for (s, n) in
                e.1.iter_mut()
                    .zip(each.chain(kinds.map(|k| &p["tokens"][k])))
            {
                *s += int(n);
            }
        }
    }

    fn add(&mut self, o: &Self) {
        self.minutes += o.minutes;
        self.turns += o.turns;
        self.tokens += o.tokens;
        self.builds += o.builds;
        for (k, v) in &o.by {
            *self.by.entry(k.clone()).or_default() += v;
        }
        for (k, v) in &o.activity {
            let e = self.activity.entry(k.clone()).or_default();
            *e = (e.0 + v.0, e.1 + v.1);
        }
        for (k, v) in &o.agents {
            let e = self.agents.entry(k.clone()).or_default();
            e.0 += v.0;
            for (s, n) in e.1.iter_mut().zip(v.1) {
                *s += n;
            }
        }
    }
}

// The whole of the task line `key` names (its feature's number and its tasks, joined), from the log's `rows`.
fn whole(rows: &[Row], key: &(String, String)) -> Option<(Vec<String>, Known, Sum)> {
    let mut own: Vec<&Row> = rows
        .iter()
        .filter(|r| key_of(r).as_ref() == Some(key))
        .collect();
    // stable: of two lines at one moment the later written stands, a `filled` one in place of the line it was filled in for
    own.sort_by_key(|r| text(r, "utc"));
    let last = own.iter().rposition(|r| !r.contains_key("after"))?;
    let at = text(own[last], "utc");
    let mut sum = Sum::default();
    sum.line(own[last]);
    // an `after` line says the line it follows; one at its very second may stand on either side of it
    let follows = own
        .iter()
        .filter(|r| text(r, "after") >= at && r.contains_key("after"));
    follows.for_each(|r| sum.line(r));
    Some((list(own[last], "for"), known(own[last]), sum))
}

fn key_of(row: &Row) -> Option<(String, String)> {
    let tasks = list(row, "tasks");
    (!tasks.is_empty()).then(|| (text(row, "feature").to_owned(), tasks.join(",")))
}

// What the tables are made from.
struct Read {
    // How many tasks were done.
    done: usize,
    tasks: Vec<Task>,
    // The repairs and fix rounds of `tasks` that are none of them.
    mends: Vec<Task>,
    // The tasks done with no line at all.
    missing: Vec<String>,
}

// The tasks a line's `key` names, each its feature's number and its id: `<feature>:<id>` is another feature's.
fn tasks_of((feature, tasks): &(String, String)) -> Vec<(String, String)> {
    let one = |t: &str| {
        let (f, t) = t.split_once(':').unwrap_or((feature, t));
        (f.to_owned(), id_key(t))
    };
    tasks.split(',').map(one).collect()
}

// Those tasks as the line spells them, each with the line's own feature.
fn as_written((feature, tasks): &(String, String)) -> Vec<(String, String)> {
    let each = tasks.split(',');
    each.map(|t| (feature.clone(), t.to_owned())).collect()
}

// Whether a line is a batch's fix-up, which no task of its batch is: each is named with its feature, and the builder is a fix-up's. A
// line with no parts does not say what its builder was, so the names alone tell.
fn fix_up(key: &(String, String), known: Known, sum: &Sum) -> bool {
    let by = || sum.agents.keys().any(|(agent, _)| agent == "fix-up");
    key.1.split(',').all(|t| t.contains(':')) && (known != Known::Whole || by())
}

// A row that stands: the tasks it names, the row, and the tasks only a line left out named beside it.
type Stand = (Vec<(String, String)>, Task, Vec<String>);

// `lines` (each its feature and the tasks it names as it spells them, for so its transcripts were found, and its row) with the work
// that two of them hold in one row alone.
fn once(mut lines: Vec<(Vec<(String, String)>, Task)>) -> Vec<Task> {
    let rank = |(ids, t): &(Vec<_>, Task)| (t.known, t.sum.tokens, ids.len());
    lines.sort_by_key(|l| std::cmp::Reverse(rank(l)));
    let mut stand: Vec<Stand> = Vec::new();
    let mut out = Vec::new();
    for (ids, task) in lines {
        if stand.iter().any(|s| ids.iter().any(|i| s.0.contains(i))) {
            out.push(ids);
        } else {
            stand.push((ids, task, Vec::new()));
        }
    }
    // a task that only a line left out names, named by the row that shares its work
    for ids in out {
        let held = |i: &(String, String)| stand.iter().any(|s| s.0.contains(i));
        let (in_one, lone): (Vec<_>, Vec<_>) = ids.into_iter().partition(held);
        let host = stand.iter_mut().find(|s| s.0.contains(&in_one[0]));
        if let Some((ids, _, with)) = host {
            with.extend(lone.iter().map(|(f, t)| format!("{f} {t}")));
            ids.extend(lone.clone());
        }
    }
    let mut rows: Vec<Task> = Vec::new();
    for (_, mut task, with) in stand {
        if !with.is_empty() {
            task.name = format!("{} (with {})", task.name, with.join(", "));
        }
        rows.push(task);
    }
    rows.sort_by(|a, b| b.sum.at_work().total_cmp(&a.sum.at_work()));
    rows
}

// The tasks `done` (feature and id) as the log's `rows` have them, `kind` a task's change kind by its feature's number and id.
fn read(
    rows: &[Row],
    done: &[(String, String)],
    kind: &mut dyn FnMut(&str, &str) -> Option<String>,
) -> Read {
    let keys: BTreeSet<(String, String)> = rows.iter().filter_map(key_of).collect();
    let mut window: BTreeSet<(String, String)> = done
        .iter()
        .map(|(f, t)| (number(f).to_owned(), id_key(t)))
        .collect();
    let (mut tasks, mut rest) = (Vec::new(), Vec::new());
    let mut logged = BTreeSet::new();
    for key in &keys {
        let Some((mends, known, sum)) = whole(rows, key) else {
            continue;
        };
        let ids = tasks_of(key);
        let mends_batch = fix_up(key, known, &sum);
        if mends_batch || !ids.iter().any(|i| window.contains(i)) {
            rest.push((key, mends, known, sum, mends_batch));
            continue;
        }
        let kind = ids.iter().find_map(|(f, t)| kind(f, t));
        logged.extend(ids);
        let row = Task {
            name: format!("{} {}", key.0, key.1),
            key: format!("{} {}", key.0, key.1),
            mem: None,
            kind: kind.unwrap_or_else(|| "untagged".to_owned()),
            mends,
            known,
            sum,
        };
        tasks.push((as_written(key), row));
    }
    let lacks = |(f, t): &&(String, String)| !logged.contains(&(number(f).to_owned(), id_key(t)));
    let missing = done.iter().filter(lacks);
    let missing = missing.map(|(f, t)| format!("{} {t}", number(f))).collect();
    window.extend(logged);
    let of_window = |m: &String| {
        let (f, t) = m.split_once(':').unwrap_or_default();
        window.contains(&(f.to_owned(), id_key(t)))
    };
    let mut mends = Vec::new();
    for (key, names, known, sum, mends_batch) in rest {
        let (name, kind, names) = if mends_batch {
            let each = key.1.split(',').map(str::to_owned).collect();
            (key.0.clone(), "fix-up", each)
        } else if key.0 == "main" {
            (format!("{} {}", key.0, key.1), "repair", names)
        } else {
            (format!("{} {}", key.0, key.1), "fix round", names)
        };
        if names.iter().any(of_window) {
            let row = Task {
                name,
                key: format!("{} {}", key.0, key.1),
                mem: None,
                kind: kind.to_owned(),
                mends: names,
                known,
                sum,
            };
            mends.push((as_written(key), row));
        }
    }
    Read {
        done: done.len(),
        tasks: once(tasks),
        mends: once(mends),
        missing,
    }
}

#[expect(
    clippy::cast_precision_loss,
    reason = "a count of tokens, far under 2^52"
)]
fn float(n: i64) -> f64 {
    n as f64
}

// Millions, to the hundredth.
fn millions(n: f64) -> String {
    fixed(n / 1e6, 2)
}

fn share(x: f64, of: f64) -> String {
    if of > 0.0 {
        format!("{}%", fixed(100.0 * x / of, 1))
    } else {
        "-".to_owned()
    }
}

fn head(out: &mut String, columns: &[&str]) {
    let rule = "|---".repeat(columns.len());
    let _ = writeln!(out, "| {} |\n{rule}|", columns.join(" | "));
}

fn line(out: &mut String, cells: &[String]) {
    let _ = writeln!(out, "| {} |", cells.join(" | "));
}

// The row of `t`: what the log does not hold of it is a dash, never a zero.
fn task_row(out: &mut String, t: &Task) {
    let when = |least: Known, said: String| {
        if t.known >= least {
            said
        } else {
            "-".to_owned()
        }
    };
    let name = if t.mends.is_empty() {
        t.name.clone()
    } else {
        format!("{} (for {})", t.name, t.mends.join(", "))
    };
    let compile = t.sum.by.get(COMPILE).copied().unwrap_or(0.0);
    let cells = [
        name,
        t.kind.clone(),
        when(Known::Whole, fixed(t.sum.at_work(), 1)),
        when(Known::Whole, fixed(t.sum.idle(), 1)),
        when(Known::Totals, millions(float(t.sum.tokens))),
        when(Known::Totals, t.sum.turns.to_string()),
        when(Known::Whole, t.sum.builds.to_string()),
        when(Known::Whole, fixed(compile, 1)),
    ];
    line(out, &[&cells[..], &memory::cells(t)].concat());
}

// The minutes of `sum`, all of `tasks` added, by the categories of `make task-time`, the idle ones among them; each share with its standard error over
// the tasks.
fn categories(out: &mut String, sum: &Sum, tasks: &[&Task]) {
    let _ = writeln!(out, "\n### Minutes by category\n");
    head(out, &["category", "min", "share"]);
    let mut by: Vec<_> = sum.by.iter().filter(|(_, m)| **m > 0.0).collect();
    by.sort_by(|a, b| b.1.total_cmp(a.1));
    for (cat, m) in by {
        let each: Vec<_> = tasks
            .iter()
            .map(|t| (t.sum.by.get(cat).copied().unwrap_or(0.0), t.sum.minutes))
            .collect();
        let error = scatter::behind(scatter::ratio(&each).map(|e| 100.0 * e));
        let cells = [cat.clone(), fixed(*m, 1), share(*m, sum.minutes) + &error];
        line(out, &cells);
    }
}

// What `sum`'s tokens and turns went on.
fn went(out: &mut String, sum: &Sum) {
    let _ = writeln!(out, "\n### By agent (tokens in millions)\n");
    head(
        out,
        &[
            "agent",
            "model",
            "min (agents overlap)",
            "tokens",
            "share",
            "turns",
            "fresh",
            "cache written",
            "cache read",
            "output",
        ],
    );
    let total = |n: &[i64; 5]| float(n[1..].iter().sum());
    let all: f64 = sum.agents.values().map(|(_, n)| total(n)).sum();
    let mut agents: Vec<_> = sum.agents.iter().collect();
    agents.sort_by(|a, b| b.1 .0.total_cmp(&a.1 .0));
    for ((agent, model), (min, n)) in agents {
        let mut cells = vec![
            agent.clone(),
            model.clone(),
            fixed(*min, 1),
            millions(total(n)),
            share(total(n), all),
            n[0].to_string(),
        ];
        cells.extend(n[1..].iter().map(|x| millions(float(*x))));
        line(out, &cells);
    }
    let _ = writeln!(out, "\n### By what a turn was for (tokens in millions)\n");
    head(out, &["activity", "tokens", "share", "turns"]);
    let all: i64 = sum.activity.values().map(|(_, t)| t).sum();
    let mut activity: Vec<_> = sum.activity.iter().collect();
    activity.sort_by_key(|(_, (_, tokens))| -tokens);
    for (class, (turns, tokens)) in activity {
        let cells = [
            class.clone(),
            millions(float(*tokens)),
            share(float(*tokens), float(all)),
            turns.to_string(),
        ];
        line(out, &cells);
    }
}

// The task at each of the 10th percentile, the median and the 90th by the minutes that held it up (nearest rank) of `tasks`, longest first: each once,
// with all it is.
fn percentiles<'a>(tasks: &[&'a Task]) -> Vec<(String, &'a Task)> {
    let mut out: Vec<(usize, String)> = Vec::new();
    for (tenths, name) in [
        (1, "10th percentile"),
        (5, "median"),
        (9, "90th percentile"),
    ] {
        let rank = (tasks.len() * tenths).div_ceil(10);
        match out.last_mut().filter(|(r, _)| *r == rank) {
            Some((_, names)) => *names = format!("{names}, {name}"),
            None => out.push((rank, name.to_owned())),
        }
    }
    // the first rank is the shortest, the list's last
    let at = |rank: usize| tasks.len().checked_sub(rank).and_then(|i| tasks.get(i));
    let found = out.into_iter().filter(|(rank, _)| *rank > 0);
    found.filter_map(|(r, n)| Some((n, *at(r)?))).collect()
}

// The prices of `model`, and whether they are its own.
fn prices(model: &str) -> ([f64; 5], bool) {
    let own = PRICES.iter().find(|(m, _)| model.starts_with(m));
    own.map_or((PRICES[0].1, false), |(_, p)| (*p, true))
}

// `n` of `model` as fresh tokens of [`BASE`], by price.
pub(super) fn weigh(model: &str, n: &Counts) -> f64 {
    let each = n[1..].iter().zip(prices(model).0);
    each.map(|(n, p)| float(*n) * p).sum::<f64>() / PRICES[0].1[0]
}

// A line's reading of the weekly percentage, written as it was read.
struct Reading<'a> {
    utc: &'a str,
    account: &'a str,
    resets: &'a str,
    percent: f64,
}

fn reading(row: &Row) -> Option<Reading<'_>> {
    // a filled line's percentage is the one of the line it stands in for
    let percent = row
        .get("percent")?
        .as_f64()
        .filter(|_| !row.contains_key("filled"))?;
    Some(Reading {
        utc: text(row, "utc"),
        account: row["account"]["name"].as_str().unwrap_or("unknown"),
        resets: text(row, "resets"),
        percent,
    })
}

// Every reading of `rows` with the moment it was read, each week given to its owner ([`owned`]); one with no such moment is left out.
fn read_at(rows: &[Row]) -> Vec<(Reading<'_>, f64)> {
    let each = rows
        .iter()
        .filter_map(|r| Some((reading(r)?, ts(text(r, "read")).ok()?)));
    let (mut readings, moments): (Vec<Reading>, Vec<f64>) = each.unzip();
    owned(&mut readings);
    readings.into_iter().zip(moments).collect()
}

// The sources in the order the tables have them.
const SOURCES: [&str; 6] = [
    sources::COORDINATOR,
    sources::BUILDERS,
    sources::SUBAGENTS,
    sources::CLOSE_OUTS,
    sources::SHORT_READS,
    sources::OTHER,
];

// What the window's hours came to.
#[derive(Default)]
struct Week {
    // Each source's counts, and their weight by price.
    sums: BTreeMap<&'static str, (Counts, f64)>,
    // The models no price is known for.
    unpriced: BTreeSet<String>,
    // The finished hours with no line, and those not finished.
    missing: Vec<String>,
    open: Vec<String>,
}

impl Week {
    // The weight of `name`'s models in the hour's line `row`, added to its sum.
    fn source(&mut self, row: &Row, name: &'static str) -> f64 {
        let models = row.get("sources").and_then(|s| s[name].as_object());
        let mut own = 0.0;
        let sum = self.sums.entry(name).or_default();
        for (model, n) in models.into_iter().flatten() {
            let n: Counts = NAMES.map(|k| int(&n[k]));
            if !prices(model).1 {
                self.unpriced.insert(model.clone());
            }
            own += weigh(model, &n);
            for (s, n) in sum.0.iter_mut().zip(n) {
                *s += n;
            }
        }
        sum.1 += own;
        own
    }
}

// THE WEEK'S OWNER: each week, known by when it resets, given to the account that logged it most, the first by name on a tie. The log's
// oldest lines name the login's account whatever week the usage hook's file held ([`super::weeks`]), so without this one account's
// column would jump between two accounts' percentages.
fn owned<'a>(readings: &mut [Reading<'a>]) {
    let mut count: BTreeMap<(&'a str, &'a str), usize> = BTreeMap::new();
    for r in readings.iter().filter(|r| r.resets != super::UNKNOWN) {
        *count.entry((r.resets, r.account)).or_default() += 1;
    }
    let mut owner: BTreeMap<&'a str, (usize, &'a str)> = BTreeMap::new();
    for ((resets, account), n) in count {
        let held = owner.entry(resets).or_insert((n, account));
        if n > held.0 {
            *held = (n, account);
        }
    }
    for r in readings.iter_mut() {
        if let Some((_, account)) = owner.get(r.resets) {
            r.account = account;
        }
    }
}

// The accounts the column names: those read inside the window, else the one last read before it.
fn accounts<'a>(readings: &[Reading<'a>], (lo, hi): (&str, &str)) -> Vec<&'a str> {
    let mut before = readings.iter().filter(|r| r.utc < hi);
    let mut named: BTreeSet<&str> = before
        .clone()
        .filter(|r| r.utc >= lo)
        .map(|r| r.account)
        .collect();
    if named.is_empty() {
        named.extend(before.next_back().map(|r| r.account));
    }
    named.into_iter().collect()
}

// `account`'s percentage last read before `end`; `readings` in the order of time.
fn used(readings: &[Reading], account: &str, end: &str) -> String {
    let mut before = readings
        .iter()
        .filter(|r| r.utc < end && r.account == account);
    before
        .next_back()
        .map_or_else(|| super::UNKNOWN.to_owned(), |r| format!("{}%", r.percent))
}

// The hours of `window`, each with its tokens by source, weighted by price, beside the weekly percentage of each account.
fn week(out: &mut String, rows: &[Row], window: (f64, f64), now: f64) {
    let _ = writeln!(
        out,
        "\n## What used the week: tokens weighted by price, in millions\n\nEach token weighed by its list price against a fresh \
         token of {BASE}, so a figure is that many of those. Hours are UTC and whole, the window's first and last among them. The \
         percentage is the last read in or before the hour, a column for each account, each week given to the account that logged \
         it most.\n"
    );
    let mut readings: Vec<Reading> = rows.iter().filter_map(reading).collect();
    readings.sort_by_key(|r| r.utc);
    owned(&mut readings);
    let named = accounts(&readings, (&utc_of(window.0), &utc_of(window.1)));
    let held = rows.iter().filter(|r| r.contains_key("hour"));
    let held: BTreeMap<&str, &Row> = held.map(|r| (text(r, "hour"), r)).collect();
    let mut columns: Vec<String> = ["hour"]
        .into_iter()
        .chain(SOURCES)
        .chain(["all"])
        .map(str::to_owned)
        .collect();
    columns.extend(named.iter().map(|a| format!("week used, {a}")));
    if named.is_empty() {
        columns.push("week used".to_owned());
    }
    head(out, &columns.iter().map(String::as_str).collect::<Vec<_>>());
    let mut all = Week::default();
    let mut hour = hour_of(window.0);
    while hour < window.1 {
        let (at, end) = (utc_of(hour), utc_of(hour + HOUR));
        hour += HOUR;
        if let Some(row) = held.get(at.as_str()) {
            let each = SOURCES.map(|name| all.source(row, name));
            let mut cells = vec![at];
            cells.extend(each.map(millions));
            cells.push(millions(each.iter().sum()));
            cells.extend(named.iter().map(|a| used(&readings, a, &end)));
            if named.is_empty() {
                cells.push(super::UNKNOWN.to_owned());
            }
            line(out, &cells);
        } else if hour + QUIET_S <= now {
            all.missing.push(at);
        } else {
            all.open.push(at);
        }
    }
    by_source(out, &all);
    notes(out, &all, &readings, window);
}

// The sums of `all` by source.
fn by_source(out: &mut String, all: &Week) {
    let _ = writeln!(out, "\nBy source over those hours (tokens in millions):\n");
    let columns = "source,weighted,share,tokens,turns,fresh,cache written,cache read,output";
    head(out, &columns.split(',').collect::<Vec<_>>());
    let whole: f64 = all.sums.values().map(|s| s.1).sum();
    for name in SOURCES {
        let (n, weighted) = all.sums.get(name).copied().unwrap_or_default();
        let mut cells = vec![
            name.to_owned(),
            millions(weighted),
            share(weighted, whole),
            millions(float(n[1..].iter().sum())),
            n[0].to_string(),
        ];
        let kinds = [n[1], n[2] + n[3], n[4], n[5]];
        cells.extend(kinds.map(|x| millions(float(x))));
        line(out, &cells);
    }
    out.push('\n');
}

// How far each account's week went inside `window`, and what the tables lack.
fn notes(out: &mut String, all: &Week, readings: &[Reading], (lo, hi): (f64, f64)) {
    let (from, to) = (utc_of(lo), utc_of(hi));
    let mut weeks: BTreeMap<(&str, &str), Vec<f64>> = BTreeMap::new();
    let inside = readings.iter().filter(|r| *r.utc >= *from && *r.utc <= *to);
    for r in inside {
        let week = weeks.entry((r.account, r.resets)).or_default();
        week.push(r.percent);
    }
    for ((account, resets), read) in &weeks {
        let (a, b) = (read[0], read[read.len() - 1]);
        let _ = writeln!(
            out,
            "{account}: {a}% to {b}% of the week that resets {resets}."
        );
    }
    let lacking = format!("No line for these hours, so in no figure above ({FILL})");
    let open = "Not finished, so not yet logged";
    for (what, hours) in [(lacking.as_str(), &all.missing), (open, &all.open)] {
        if !hours.is_empty() {
            let _ = writeln!(out, "{what}: {}.", hours.join(", "));
        }
    }
    if !all.unpriced.is_empty() {
        let named: Vec<&str> = all.unpriced.iter().map(String::as_str).collect();
        let _ = writeln!(
            out,
            "No price is known for {}: weighed as {BASE}.",
            named.join(", ")
        );
    }
}

// The report over `window` from `read` and the log's `rows`.
fn render(read: &Read, rows: &[Row], window: (f64, f64), now: f64) -> String {
    let mut out = String::new();
    let _ = writeln!(
        out,
        "# Time, turns and tokens, {} to {}\n\n{} task(s) done on develop, from the usage log; a task's figures are its whole, the work \
         before the window too.\n",
        iso_of(window.0),
        iso_of(window.1),
        read.done
    );
    let mut named = |what: &str, names: &[String]| {
        if !names.is_empty() {
            let _ = writeln!(out, "{what}: {}.\n", names.join("; "));
        }
    };
    let all = || read.tasks.iter().chain(&read.mends);
    let of = |k: Known| -> Vec<String> {
        let those = all().filter(|t| t.known == k);
        those.map(|t| t.name.clone()).collect()
    };
    named(
        &format!("No logged line, so in no figure below ({FILL})"),
        &read.missing,
    );
    named(
        &format!("A line that holds no figure, its transcripts not found ({FILL})"),
        &of(Known::None),
    );
    named(
        &format!("Turns and tokens logged but no minutes nor what they went on, so in the table of the tasks alone ({FILL})"),
        &of(Known::Totals),
    );
    let timed: Vec<&Task> = read
        .tasks
        .iter()
        .filter(|t| t.known == Known::Whole)
        .collect();
    held::median(&mut out, &timed);
    out.push_str("## The tasks, longest first (tokens in millions)\n\n");
    head(
        &mut out,
        &[
            "task",
            "kind",
            "min held up",
            "min idle",
            "tokens",
            "turns",
            "builds",
            "build min",
            "peak GiB",
            "mean GiB",
        ],
    );
    all().for_each(|t| task_row(&mut out, t));
    let mut sum = Sum::default();
    let whole: Vec<&Task> = all().filter(|t| t.known == Known::Whole).collect();
    whole.iter().for_each(|t| sum.add(&t.sum));
    let _ = writeln!(
        out,
        "\n## What they went on together\n\n{} min, {} million tokens, {} turns, {} builds.",
        fixed(sum.minutes, 1),
        millions(float(sum.tokens)),
        sum.turns,
        sum.builds
    );
    categories(&mut out, &sum, &whole);
    let held: Vec<f64> = timed.iter().map(|t| t.sum.at_work()).collect();
    went(&mut out, &sum);
    for (name, t) in percentiles(&timed) {
        // the 10th and 90th are read by no look and get none
        let error = scatter::median(&held).filter(|_| name.contains("median"));
        let _ = writeln!(
            out,
            "\n## The {name} task by the minutes that held it up: {} ({})\n\n{}{} min, {} million tokens, {} turns, {} builds.\n",
            t.name,
            t.kind,
            fixed(t.sum.at_work(), 1),
            scatter::behind(error),
            millions(float(t.sum.tokens)),
            t.sum.turns,
            t.sum.builds
        );
        held::table(&mut out, &t.sum);
        went(&mut out, &t.sum);
    }
    let window_tasks: Vec<&Task> = read.tasks.iter().collect();
    memory::section(&mut out, &window_tasks);
    week(&mut out, rows, window, now);
    out.push_str(&hand_ins::said(rows, window, now));
    out
}

fn common_of(root: &Path) -> Result<PathBuf, String> {
    l7r_text::layout::common_dir(root)
        .ok_or_else(|| format!("{} is in no repository", root.display()))
}

// The report of `root`'s repository over `since` to `until` (none: `now`).
fn run(
    root: &Path,
    (since, until): (&str, &str),
    task: Option<(String, String)>,
    now: u64,
) -> Result<String, String> {
    let common = common_of(root)?;
    let rows = log(&common);
    let mut lines: BTreeMap<String, BTreeMap<String, String>> = BTreeMap::new();
    let mut kind = |feature: &str, id: &str| {
        let of = lines.entry(feature.to_owned());
        let of = of.or_insert_with(|| change_kind::lines(root, feature));
        let tag = change_kind::of(of.get(&id_key(id))?)?.ok()?;
        Some(tag.written())
    };
    if let Some(of) = task {
        return held::of_task(
            &read(&held::rows_of(rows, &of), &[of.clone()], &mut kind),
            &of,
        );
    }
    let hi = if until.is_empty() {
        secs(now)
    } else {
        ts(until)?
    };
    let lo = ts(&since_of(since, secs(now))?)?;
    if lo >= hi {
        return Err(format!(
            "SINCE={} is not before its end, {}",
            iso_of(lo),
            iso_of(hi)
        ));
    }
    let done: Vec<(String, String)> = ticked::on_develop(root, (lo, hi))?
        .into_iter()
        .map(|(_, k)| k)
        .collect();
    let mut got = read(&rows, &done, &mut kind);
    let mem = memory::read(&common);
    let all = got.tasks.iter_mut().chain(&mut got.mends);
    all.for_each(|t| t.mem = mem.get(&t.key).copied());
    Ok(render(&got, &rows, (lo, hi), secs(now)))
}

// `l7r-gate measure task-time-turns-and-tokens [--root <tree>] [--since 24h|last|ISO] [--until ISO] [--task <id> [--feature <feature>]]`: a
// task with no feature is a standalone one. `last` starts where the last
// `make task-time SINCE=last` ended, and leaves that marker where it is.
// PROCESS: TASK_USAGE_LOGGED.reported_from_log_alone
#[must_use]
pub fn cli(args: &[String], now: u64) -> Reply {
    let specs = ["--since", "--until", "--root", "--task", "--feature"].map(Spec::value);
    let p = match parse_with(args, &specs, 0) {
        Ok(p) => p,
        Err(why) => {
            let usage = format!("usage: l7r-gate measure task-time-turns-and-tokens [--root <tree>] [--since 24h|last|ISO] [--until ISO] [--task <id> [--feature <feature>]]\n{why}\n");
            return reply(String::new(), usage, 2);
        }
    };
    let root = Path::new(p.text("--root", "."));
    let mut since = p.text("--since", "24h").to_owned();
    if since == "last" {
        since = asked::last(&asked::marker(root)).unwrap_or_else(|| "24h".to_owned());
    }
    let task = Some(p.text("--task", "")).filter(|t| !t.is_empty());
    let task = task.map(|t| {
        (
            number(p.text("--feature", "standalone")).to_owned(),
            t.to_owned(),
        )
    });
    match run(root, (&since, p.text("--until", "")), task, now) {
        Ok(said) => reply(said, String::new(), 0),
        Err(why) => reply(
            String::new(),
            format!("task-time-turns-and-tokens: {why}\n"),
            1,
        ),
    }
}

#[cfg(test)]
mod tests;
