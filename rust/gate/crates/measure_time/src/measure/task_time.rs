// THE TASK TIME BREAKDOWN, `make task-time [SINCE=24h|last|<ISO>] [UNTIL=<ISO>] [F=<feature>]`: where the time of each task LANDED in the
// window went, by category and by make target or program. It reads the runs, phases and agents that `make where-time` reads.
//
// It covers every feature at once. A day's main session works on several features, and its lines stand in the log of whichever was
// active, so a report on one feature books the hours of the others as time spent elsewhere. Here every log is read, each line is tagged
// with its log's feature, and a task is keyed by (feature, task).
//
// Each row has two figures:
// - MINUTES are machine minutes: every main session's and builder's own time, every review agent's span, every Bash run and every page
//   session's phase. They overlap, and their percentages are of the summed minutes.
// - BLOCKING minutes are by task and dependency: a minute blocks a task if the task's next step waited on it. Each second of a main
//   session's clock is booked once for each task it blocks (the rules are in `book`), so the sum can pass the clock where tasks ran side
//   by side. A wait on work that blocked no task is named apart and never counts as blocking.
//
// The denominators are kept apart. Waiting on the GM is shown as a share of the whole and left out of every other percentage. The rest is
// split into two sides, each with its own total: the tasks' side, which holds the minutes a task waited on a landing too (`cross`), and
// the landings' side, which is every batch's time and every carry. No row is a percentage of the other side's total.

use std::collections::{BTreeMap, HashMap};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use karo_gate_core::record::args::{given_root, parse_with, Spec};
use karo_lane_facts::machine_load;
use karo_text::layout::common_git_dir;
use serde_json::Value;

use super::events::{fixed, get, hhmm, is, load_cut, names, or_s, s, t_of, ts, Event, Raised};
use super::reply;
pub use super::shared::{asked, held, iso_of, program, since_of, ticked};
use super::shared::{bases, repos};
use super::where_time::columns;
use crate::Reply;

pub mod beside;
pub mod book;
pub mod compare;
pub mod cross;
mod gathered;
pub mod handed;
pub mod headless;
pub mod lints;
mod listed;
pub mod models;
mod prepared;
pub mod progress;
pub mod reuse;
pub mod sized;
mod slots;
pub mod tiers;
mod top;
pub mod turns;
pub mod wakes;
pub mod warm;

use book::{is_tier, Batch, Cell, Key, Ledger, Page, Pick, CARRY};
pub use gathered::waited;
use gathered::{booked, flown, gather, waited_last};
use prepared::Prepared;

// Every event log in the root's git common directory, each once, as (feature, path); the feature is the file's name.
#[must_use]
pub fn all_logs(root: &Path) -> Vec<(String, PathBuf)> {
    let mut seen: Vec<PathBuf> = Vec::new();
    let mut out = Vec::new();
    for (_, common) in repos(root) {
        let dir = common.join("karo-events");
        for n in names(&dir).into_iter().filter(|n| {
            Path::new(n)
                .extension()
                .is_some_and(|e| e.eq_ignore_ascii_case("jsonl"))
        }) {
            let p = dir.join(&n);
            let real = std::fs::canonicalize(&p).unwrap_or(p.clone());
            if !seen.contains(&real) {
                seen.push(real);
                out.push((n.trim_end_matches(".jsonl").to_owned(), p));
            }
        }
    }
    out
}

// Each task's FIRST start, from the lines `make task-start` writes to `task-starts.jsonl`.
#[must_use]
pub fn starts(root: &Path) -> BTreeMap<Key, f64> {
    let mut out: BTreeMap<Key, f64> = BTreeMap::new();
    for (_, common) in repos(root) {
        let p = common.join("task-starts.jsonl");
        // A start that `make task-unstart` took back is no start.
        let text = karo_records::features::marks::live_starts(
            &std::fs::read_to_string(&p).unwrap_or_default(),
        );
        for v in text
            .lines()
            .filter_map(|l| serde_json::from_str::<Value>(l).ok())
        {
            let (Some(f), Some(t), Some(at)) = (
                v.get("feature").and_then(Value::as_str),
                v.get("task").and_then(Value::as_str),
                v.get("utc")
                    .and_then(Value::as_str)
                    .and_then(|u| ts(u).ok()),
            ) else {
                continue;
            };
            let e = out.entry((f.to_owned(), t.to_owned())).or_insert(at);
            *e = e.min(at);
        }
    }
    out
}

// The lines the report reads.
pub struct Loaded {
    // The lines of every log inside the window, each tagged with its log's `feature`, in time order.
    pub stream: Vec<Event>,
    // The lines set aside from the stream (`Phase` and `BgEnd`), tagged the same way.
    pub aside: Vec<Event>,
    // The window, in seconds since the epoch.
    pub window: (f64, f64),
}

// The lines of one log from `since` to `until`, each tagged with the log's feature: those of the stream, in time order, and those set aside.
fn log_lines(
    (feature, p): &(String, PathBuf),
    since: &str,
    until: &str,
) -> Result<(Vec<Event>, Vec<Event>), Raised> {
    // The set-aside lines are read to the end of the logs, past `until`: a run's end may be written after the window.
    let got = load_cut(std::slice::from_ref(p), &[], (since, ""), until)?;
    let tag = |mut e: Event| {
        e.insert("feature", &Value::String(feature.clone()));
        e
    };
    let inside = |e: &Event| until.is_empty() || s(e, "t").as_str() <= until;
    let mut keyed = Vec::with_capacity(got.stream.len());
    for e in got.stream.into_iter().filter(inside) {
        keyed.push((t_of(&e)?, tag(e)));
    }
    // The soft cap's stop and raise are set-aside lines that the booking needs in the stream (`book::capped`). They book no gap of their own.
    for e in got
        .aside
        .iter()
        .filter(|e| is(e, "src", "soft-cap") && inside(e))
    {
        keyed.push((t_of(e)?, tag(e.clone())));
    }
    keyed.sort_by(|a, b| a.0.total_cmp(&b.0));
    let stream = keyed.into_iter().map(|(_, e)| e).collect();
    Ok((stream, got.aside.into_iter().map(tag).collect()))
}

// The window from `since` to `until`, in seconds since the epoch; with no `until`, to the time `last` of the last line. `since` is never
// empty, because the command line defaults it to 24h.
fn window_of(since: &str, until: &str, last: f64) -> Result<(f64, f64), Raised> {
    let lo = ts(since)?;
    let hi = if until.is_empty() {
        lo.max(last)
    } else {
        ts(until)?
    };
    Ok((lo, hi))
}

// Reads the lines of `logs` from `since` to `until` and tags each with its log's feature. They are held: a report of a long window reads
// them through files (`prepared`).
//
// # Errors
//
// A log cannot be read, a line of it is JSON but no object, or an event's time cannot be read.
pub fn load(logs: &[(String, PathBuf)], since: &str, until: &str) -> Result<Loaded, Raised> {
    let (mut keyed, mut aside, mut last) = (Vec::new(), Vec::new(), f64::NEG_INFINITY);
    for log in logs {
        let (lines, apart) = log_lines(log, since, until)?;
        for e in lines {
            keyed.push((t_of(&e)?, e));
        }
        for e in &apart {
            last = last.max(t_of(e)?);
        }
        aside.extend(apart);
    }
    keyed.sort_by(|a, b| a.0.total_cmp(&b.0));
    last = keyed.last().map_or(last, |k| last.max(k.0));
    Ok(Loaded {
        stream: keyed.into_iter().map(|(_, e)| e).collect(),
        aside,
        window: window_of(since, until, last)?,
    })
}

// The tasks that `make land` landed inside the window, each as (time, key), from the `end` phases of the landings that succeeded. A
// landing may name a task of another feature as `<number>:T<n>`, since one batch can land the tasks of several; it is booked to its own
// feature. `only` holds the list to one feature. A task that was ticked by another route is read by [`ticked`].
//
// # Errors
//
// A line has no time that can be read.
pub fn landed(
    aside: &[Event],
    (lo, hi): (f64, f64),
    only: &str,
) -> Result<Vec<(f64, Key)>, Raised> {
    let mut out: Vec<(f64, Key)> = Vec::new();
    for e in aside
        .iter()
        .filter(|e| is(e, "ev", "Phase") && is(e, "src", "land") && is(e, "step", "end"))
    {
        let t = t_of(e)?;
        if get(e, "landed").as_bool() != Some(true) || t < lo || t > hi {
            continue;
        }
        let feature = or_s(e, "feature");
        for task in get(e, "tasks")
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
        {
            let k = own_key(aside, &feature, task);
            let number = k.0.split('-').next().unwrap_or_default();
            if !only.is_empty() && number != only && k.0 != only {
                continue;
            }
            if !out.iter().any(|(_, x)| *x == k) {
                out.push((t, k));
            }
        }
    }
    Ok(out)
}

// The key of a task a landing names. `<number>:T<n>` belongs to the feature of that number: the landing's own, else the one a line of
// `aside` names, else the bare number. A plain id belongs to the landing's feature.
fn own_key(aside: &[Event], feature: &str, task: &str) -> Key {
    let Some((number, id)) = super::shared::split_own(task) else {
        return (feature.to_owned(), task.to_owned());
    };
    let of = |f: &str| f.split('-').next() == Some(number);
    let named = if of(feature) {
        feature.to_owned()
    } else {
        aside
            .iter()
            .map(|e| or_s(e, "feature"))
            .find(|f| of(f))
            .unwrap_or_else(|| number.to_owned())
    };
    (named, id.to_owned())
}

// The phases of the page sessions, which a detached runner starts.
//
// # Errors
//
// A phase has no start or end that can be read.
pub fn pages(aside: &[Event]) -> Result<Vec<Page>, Raised> {
    let mut out = Vec::new();
    for e in aside
        .iter()
        .filter(|e| is(e, "ev", "Phase") && is(e, "src", "page-session"))
    {
        let span = |k: &str| {
            get(e, k)
                .as_str()
                .map_or(Err(format!("TypeError: a Phase line's {k} is no text")), ts)
        };
        let task = or_s(e, "task");
        out.push(Page {
            t0: span("t0")?,
            t1: span("t1")?,
            key: (
                or_s(e, "feature"),
                if task.is_empty() {
                    "-".to_owned()
                } else {
                    task
                },
            ),
            sid: or_s(e, "name"),
            blocks: or_s(e, "blocks"),
        });
    }
    Ok(out)
}

fn pct(x: f64, of: f64) -> String {
    if of > 0.0 {
        format!("{}%", fixed(100.0 * x / of, 1))
    } else {
        "-".to_owned()
    }
}

fn m(x: f64) -> String {
    fixed(x / 60.0, 1)
}

// A category and its cell.
type CatRows = Vec<(String, Cell)>;
// A target, the category it is booked to, its number of runs and its cell.
type TargetRows = Vec<(String, String, usize, Cell)>;

// The sums by category and by target, over the keys that `pick` takes.
fn sums(l: &Ledger, pick: Pick) -> (CatRows, TargetRows) {
    let mut cats: HashMap<&str, Cell> = HashMap::new();
    let mut targets: HashMap<&str, (String, usize, Cell)> = HashMap::new();
    for (cat, target, c) in book::picked(&l.cells, pick) {
        let e = cats.entry(cat).or_default();
        e.min += c.min;
        e.block += c.block;
        e.fg += c.fg;
        if !target.is_empty() {
            // A run's phases are booked to categories of their own, so a target shows the category that the rest of its run is booked to.
            let to = l.books_to.get(target).map_or(cat, String::as_str);
            let t = targets
                .entry(target)
                .or_insert_with(|| (to.to_owned(), 0, Cell::default()));
            t.2.min += c.min;
            t.2.block += c.block;
        }
    }
    for (target, n) in l.runs_of(pick) {
        if let Some(t) = targets.get_mut(target) {
            t.1 += n;
        }
    }
    let mut c: Vec<(String, Cell)> = cats
        .into_iter()
        .map(|(k, v)| (k.to_owned(), v))
        .filter(|(_, v)| v.min + v.block > 0.0)
        .collect();
    c.sort_by(|a, b| {
        (b.1.block.total_cmp(&a.1.block))
            .then(b.1.min.total_cmp(&a.1.min))
            .then(a.0.cmp(&b.0))
    });
    let mut t: Vec<(String, String, usize, Cell)> = targets
        .into_iter()
        .map(|(k, (cat, n, v))| (k.to_owned(), cat, n, v))
        .filter(|x| x.3.min + x.3.block > 0.0)
        .collect();
    t.sort_by(|a, b| {
        (b.3.block.total_cmp(&a.3.block))
            .then(b.3.min.total_cmp(&a.3.min))
            .then(a.0.cmp(&b.0))
    });
    (c, t)
}

fn total(c: &[(String, Cell)]) -> Cell {
    c.iter().fold(Cell::default(), |a, (_, x)| Cell {
        min: a.min + x.min,
        block: a.block + x.block,
        fg: a.fg + x.fg,
    })
}

// The category of a main session's time from the weekly soft cap's stop to the cap's raise (`book::capped`).
pub const SOFT_CAP: &str = "waiting on the soft cap";

// Whether a category is waiting on the GM, in his turn or while he is away. Waiting on the soft cap counts with it, since only he can end
// it before the week does.
fn is_gm(cat: &str) -> bool {
    cat.starts_with("the GM") || cat == SOFT_CAP
}

// What `cats` sum to without the waits of [`is_gm`].
fn working(cats: &[(String, Cell)]) -> Cell {
    let gm = total(
        &cats
            .iter()
            .filter(|(c, _)| is_gm(c))
            .cloned()
            .collect::<Vec<_>>(),
    );
    let all = total(cats);
    Cell {
        min: all.min - gm.min,
        block: all.block - gm.block,
        fg: all.fg - gm.fg,
    }
}

// The three totals that the report's percentages are of.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Sides {
    // Everything booked, the waits on the GM included.
    pub whole: Cell,
    // The tasks' side without those waits; its blocking includes the time a task waited on a landing.
    pub tasks: Cell,
    // The landings' side: every batch's time and every carry.
    pub landings: Cell,
}

// Whether a cell belongs to the landings' side.
fn landing_side(key: &Key, cat: &str) -> bool {
    !is_gm(cat) && (is_tier(key) || cat == CARRY)
}

// The three totals, from the ledger and the seconds in which a task waited on a landing.
fn sides(l: &Ledger, cross: f64) -> Sides {
    let mut d = Sides::default();
    for ((key, cat, _), c) in &l.cells {
        d.whole.min += c.min;
        d.whole.block += c.block;
        let side = if landing_side(key, cat) {
            &mut d.landings
        } else if is_gm(cat) {
            continue;
        } else {
            &mut d.tasks
        };
        side.min += c.min;
        side.block += c.block;
    }
    d.tasks.block += cross;
    d
}

// Writes the two tables of a task or a group of tasks. A row of waiting on the GM is a percentage of the whole; every other row is one of
// the working time, both of the task's own and of its side of the window: the landings' side for a carry's row or where `tier` is set,
// else the tasks' side.
fn tables(
    out: &mut String,
    cats: &[(String, Cell)],
    targets: &[(String, String, usize, Cell)],
    d: &Sides,
    tier: bool,
) {
    let side = |cat: &str| {
        if tier || cat == CARRY {
            d.landings
        } else {
            d.tasks
        }
    };
    let (me, me_w) = (total(cats), working(cats));
    let mine: Cell = cats
        .iter()
        .filter(|(c, _)| !is_gm(c) && (tier || c != CARRY))
        .fold(Cell::default(), |a, (_, x)| Cell {
            min: a.min + x.min,
            block: a.block + x.block,
            fg: 0.0,
        });
    let (all, work) = (d.whole, side(""));
    out.push_str("| category | minutes | % of task | % of window | blocking | % of task | % of window |\n|---|---|---|---|---|---|---|\n");
    for (cat, c) in cats {
        let (t, w) = if is_gm(cat) {
            (me, all)
        } else {
            (me_w, side(cat))
        };
        let _ = writeln!(
            out,
            "| {cat} | {} | {} | {} | {} | {} | {} |",
            m(c.min),
            pct(c.min, t.min),
            pct(c.min, w.min),
            m(c.block),
            pct(c.block, t.block),
            pct(c.block, w.block)
        );
    }
    let _ = writeln!(
        out,
        "| all | {} | | {} | {} | | {} |",
        m(me.min),
        pct(me.min, all.min),
        m(me.block),
        pct(me.block, all.block)
    );
    let _ = writeln!(
        out,
        "| working (all but waiting on the GM or the soft cap) | {} | | {} | {} | | {} |\n",
        m(me_w.min),
        pct(mine.min, work.min),
        m(me_w.block),
        pct(mine.block, work.block)
    );
    out.push_str("| make target or program | books to | runs | minutes | % of task | % of window | blocking | % of task | % of window | minutes per run |\n|---|---|---|---|---|---|---|---|---|---|\n");
    // A target's runs have their minutes per run beside them and no percentage, which says nothing for a count.
    for (t, cat, n, c) in targets {
        let per = beside::per_run(*n, c.min);
        let _ = writeln!(
            out,
            "| {t} | {cat} | {n} | {} | {} | {} | {} | {} | {} | {per} |",
            m(c.min),
            pct(c.min, me_w.min),
            pct(c.min, side(cat).min),
            m(c.block),
            pct(c.block, me_w.block),
            pct(c.block, side(cat).block)
        );
    }
    out.push('\n');
}

// Writes the two lines below the totals: what was waited on without blocking a task, and how many actors worked at once.
fn beside(out: &mut String, l: &Ledger) {
    let mut free: Vec<(&String, &f64)> = l.free.iter().collect();
    free.sort_by(|a, b| b.1.total_cmp(a.1).then(a.0.cmp(b.0)));
    let _ = writeln!(
        out,
        "Waited on, blocking no task (a page session or research pass whose brief names none, work whose clue is `Blocks: none`): {} min{}.\n",
        m(l.free.values().sum()),
        free.iter().fold(String::new(), |mut o, (c, x)| {
            let _ = write!(o, " - {c} {}", m(**x));
            o
        })
    );
    let n = l.at_once;
    let _ = writeln!(
        out,
        "Working at once (main sessions in their own turns and runs, agents, page sessions), minutes of the window: none {}, one {}, two {}, three or more {}.\n",
        m(n[0]),
        m(n[1]),
        m(n[2]),
        m(n[3])
    );
}

// Writes the five biggest blocking categories of the tasks' side, and whether each could run in parallel.
fn biggest(out: &mut String, l: &Ledger, d: &Sides) {
    out.push_str(
        "## The biggest blocking on the tasks' side, and whether it could run in parallel\n\n",
    );
    let mut by_block = sums(l, Pick::Where(&|x| !is_tier(x))).0;
    by_block.sort_by(|a, b| b.1.block.total_cmp(&a.1.block));
    for (cat, c) in by_block
        .iter()
        .filter(|(cat, c)| c.block > 0.0 && !is_gm(cat) && cat != CARRY)
        .take(5)
    {
        let how = if c.fg > 0.0 {
            format!(
                "{} of it a foreground run its actor waited on, which could run in the background beside other work; the rest already in the background and waited on",
                pct(c.fg, c.block)
            )
        } else {
            "serial in its actor (a model's turn, an agent's span or a wait): parallel only across more actors".to_owned()
        };
        let _ = writeln!(
            out,
            "- {cat}: {} min blocking ({} of the tasks' side's working blocking) - {how}",
            m(c.block),
            pct(c.block, d.tasks.block)
        );
    }
    out.push_str("\n(the parallel reading is a proxy, measured: the share of a category's blocking that was a foreground run in its actor; \
                   the landings' side is in the second tier's section)\n\n");
}

// The whole report as text. `l` is the ledger of the window, and `whole` the one read back to `from`, from which each landed task's own
// tables are taken.
#[must_use]
pub fn render(
    (l, whole): (&Ledger, &Ledger),
    (landed, batches): (&[(f64, Key)], &[Batch]),
    (window, from, starts): ((f64, f64), f64, &BTreeMap<Key, f64>),
    (runs, cross): (&columns::Runs, &cross::Cross),
    more: &beside::Extra,
) -> String {
    let all_c = sums(l, Pick::Where(&|_| true)).0;
    let (all, work) = (total(&all_c), working(&all_c));
    let capped = total(
        &all_c
            .iter()
            .filter(|(c, _)| c == SOFT_CAP)
            .cloned()
            .collect::<Vec<_>>(),
    );
    let d = sides(l, cross.both);
    let keys: Vec<&Key> = landed.iter().map(|(_, k)| k).collect();
    let landed_block = total(&sums(l, Pick::Where(&|x| keys.contains(&x))).0).block;
    let mut out = format!(
        "# The task time breakdown, {} to {} UTC ({} tasks landed)\n\nminutes {} (machine, overlapping), blocking {} (by task and dependency: \
         each task's own turns and what its next step waited on, summed over tasks, so it passes the clock where tasks ran side by side, in one session or across clones; \
         the landed tasks' {})\n\n\
         Waiting on the GM: {} min blocking, {} of the window's blocking; waiting on the soft cap (471 T15): {} min blocking, {} of it. \
         Both are left out of every other percentage: the GM's rows are \
         percentages of the whole (the task's, the window's), every other row's - minutes and blocking, of the task and of the window - \
         of its own side's working time, the GM's less (451 T510: the two sides' denominators are apart): the tasks' side {} min, {} min \
         blocking ({} of it a task waiting on a landing), the landings' side (every batch landing and every carry) {} min, {} min \
         blocking.\n\n",
        iso_of(window.0),
        iso_of(window.1),
        landed.len(),
        m(all.min),
        m(all.block),
        m(landed_block),
        m(all.block - work.block - capped.block),
        pct(all.block - work.block - capped.block, all.block),
        m(capped.block),
        pct(capped.block, all.block),
        m(d.tasks.min),
        m(d.tasks.block),
        m(cross.both),
        m(d.landings.min),
        m(d.landings.block)
    );
    let _ = writeln!(out, "The machine in the window: {}. A minute here is a clock minute: held against another window's, it wants that window's load beside it (make measure-compare).\n", machine_load::words(more.load.as_ref()));
    beside(&mut out, l);
    top::window_table(&mut out, l, &d, cross);
    top::task_lines(&mut out, whole, landed, batches);
    beside::table(&mut out, whole, landed, more);
    models::table(&mut out, landed, more);
    beside::groups(&mut out, (whole, l), landed);
    top::second_tier(&mut out, l, batches, window, &d);
    book::lane::moves_line(&mut out, &more.moves, window);
    wakes::line(&mut out, &more.wakes);
    handed::table(&mut out, &more.hand_ins);
    lints::table(&mut out, &more.lint_reds);
    reuse::table(&mut out, &more.reuse, more.trees);
    biggest(&mut out, l, &d);
    book::loops::table(&mut out, l);
    for (t, k) in landed {
        let _ = writeln!(
            out,
            "## {} {} (landed {}{})\n",
            k.0,
            k.1,
            hhmm(*t),
            cut_note(starts.get(k).copied(), from)
        );
        // The task's WHOLE time, read back to `from`: the window decides which tasks are listed, not how much of their time.
        let (c, tg) = sums(whole, Pick::Key(k));
        let (w, inside) = (total(&c), total(&sums(l, Pick::Key(k)).0));
        let _ = writeln!(
            out,
            "Its whole time, from {}: {} min, {} min blocking; inside the window {} min ({} of it), {} min blocking ({}); its % of window is its whole time against its side's totals, so it can pass 100%.\n",
            iso_of(from),
            m(w.min),
            m(w.block),
            m(inside.min),
            pct(inside.min, w.min),
            m(inside.block),
            pct(inside.block, w.block)
        );
        out.push_str(&beside::line(whole, k, &c, more));
        out.push('\n');
        beside::own_table(&mut out, whole, k);
        tables(&mut out, &c, &tg, &d, false);
        listed::listing(&mut out, whole, k);
    }
    out.push_str(
        "## The rest of the window: tasks not landed in it, and time under no task (`-`); the second tier's is in its own section\n\n",
    );
    let (c, tg) = sums(l, Pick::Where(&|x| !keys.contains(&x) && !is_tier(x)));
    tables(&mut out, &c, &tg, &d, false);
    out.push_str("## The whole window, the tasks' side (a carry's rows of the landings' side, its % of window of that side's)\n\n");
    let (c, tg) = sums(l, Pick::Where(&|x| !is_tier(x)));
    tables(&mut out, &c, &tg, &d, false);
    footnote(&mut out, landed, (from, starts), runs, window.0);
    let waited: f64 = l
        .cells
        .iter()
        .filter(|((_, c, _), _)| c == columns::SLOT_WAIT)
        .map(|(_, c)| c.min)
        .sum();
    out.push_str(&slots::note(runs, waited, window));
    out
}

// Writes the report's last lines: the landed tasks whose time is cut at the read-back, and what could not be booked.
fn footnote(
    out: &mut String,
    landed: &[(f64, Key)],
    (from, starts): (f64, &BTreeMap<Key, f64>),
    runs: &columns::Runs,
    since: f64,
) {
    // Nothing before `from` is read, so a task that started earlier, or has no start recorded, is named as cut.
    let cut: Vec<String> = landed
        .iter()
        .filter(|(_, k)| starts.get(k).is_none_or(|s| *s < from))
        .map(|(_, k)| format!("{} {}", k.0, k.1))
        .collect();
    let _ = writeln!(
        out,
        "Cut at the read-back ({}, `BACK=` reads further): {} - a landed task started before it, or with no start in `task-starts.jsonl`, \
         carries only its time from there.\n",
        iso_of(from),
        if cut.is_empty() { "none".to_owned() } else { cut.join(", ") }
    );
    let _ = writeln!(
        out,
        "Unbooked, named: {} Bash calls refused before running (no run); {} phases tied to no run ({} min, not in the minutes); a wait with \
         nothing in flight is `{} - <class>`, its class what came just before and after it, one not yet classed `unexplained` with the \
         line that followed it; with only a monitor and no page session `{}`; a builder's time inside its span no line of its accounts for \
         `{}`; a command no transcript holds `{}`. Wait loops do no work: their minutes are the time they were held open, and their blocking \
         is booked to what they waited on{}. (feature 451 T243, the task time breakdown)",
        runs.refused,
        runs.loose.0,
        m(runs.loose.1),
        book::NOTHING,
        book::MONITOR,
        book::UNLINED,
        book::UNREAD,
        columns::scratch_note(&runs.scratch, since)
    );
}

// What a landed task's heading adds where its time is cut at the read-back.
fn cut_note(start: Option<f64>, from: f64) -> String {
    match start {
        Some(s) if s >= from => String::new(),
        Some(s) => format!(
            "; started {}, before the read-back: its time before {} is not in its tables",
            iso_of(s),
            iso_of(from)
        ),
        None => format!(
            "; no start recorded: its time before {} may be missing",
            iso_of(from)
        ),
    }
}

// The figures that `make measure-compare` sets side by side, as numbers: the same gathering and booking as the report's, so that the two
// always agree.
//
// # Errors
//
// A log, a line or a transcript cannot be read.
pub fn figures(
    root: &Path,
    (since, until, back_h): (&str, &str, f64),
    only: &str,
    projects: &Path,
) -> Result<compare::Figures, Raised> {
    let mut g = gather(root, (since, until, back_h), projects, false)?;
    let flown = flown(&g)?;
    let (l, _) = booked(&mut g, &flown)?;
    let cross = waited_last(&mut g);
    g.got.stream.whole()?;
    // A task ticked by another route than `make land` has landed too.
    let landed = ticked::with(
        landed(&g.got.aside, g.window, only)?,
        &ticked::ticks(root, (g.window.0 - back_h * 3600.0, g.window.1), only)?,
        g.window.0,
    )
    .len();
    let all = total(&sums(&l, Pick::Where(&|_| true)).0);
    let work = working(&sums(&l, Pick::Where(&|_| true)).0);
    Ok(compare::Figures {
        window: g.window,
        landed,
        sides: sides(&l, cross.both),
        gm_block: all.block - work.block,
        tasks: top::folded(&l, &|k, c| !landing_side(k, c) && !is_gm(c)),
        landings: top::folded(&l, &|k, c| landing_side(k, c)),
        cross,
        load: machine_load::over(&common_git_dir(root), &[g.window]),
        tokens: compare::tokens(&common_git_dir(root), g.window),
    })
}

// The report over the root's event logs and the transcripts under `projects`, and the end of the window it used.
//
// # Errors
//
// A log, a line or a transcript cannot be read.
pub fn run(
    root: &Path,
    (since, until, back_h): (&str, &str, f64),
    only: &str,
    projects: &Path,
) -> Result<(String, f64), Raised> {
    let mut g = gather(root, (since, until, back_h), projects, true)?;
    let flown = flown(&g)?;
    let landed = ticked::with(
        landed(&g.got.aside, g.window, only)?,
        &ticked::ticks(root, (g.window.0 - back_h * 3600.0, g.window.1), only)?,
        g.window.0,
    );
    // read of the transcripts' calls and tokens, which the booking lets go
    let mut x = extra(
        root,
        (&g.got, &flown.agents, &flown.pages),
        &g.subs,
        (&landed, &g.batches, g.window.0),
        (&g.holds, &g.pools),
    );
    let (l, whole) = booked(&mut g, &flown)?;
    drop(flown);
    let waited = waited_last(&mut g);
    let (got, batches, window) = (&g.got, &g.batches, g.window);
    let runs = &g.runs;
    x.trees = models::trees(&waited, window);
    x.hand_ins = handed::of(&got.aside, window)?;
    x.lint_reds = lints::of(&got.aside, window)?;
    x.reuse = reuse::of(&g.pools, &landed, &x.turns);
    x.moves = book::lane::moves_of(&bases(root));
    x.wakes = wakes::of(&got.aside, window)?;
    x.load = machine_load::over(&common_git_dir(root), &[window]);
    got.stream.whole()?;
    let mut text = render(
        (&l, &whole),
        (&landed, batches),
        (window, got.window.0, &starts(root)),
        (runs, &waited),
        &x,
    );
    let keys: Vec<book::Key> = landed.iter().map(|(_, k)| k.clone()).collect();
    text.push_str(&super::regressions::window(root, window, only, &keys)?);
    Ok((text, window.1))
}

// What the report prints beside each landed task's minutes: its size, read from git, and its turns and tokens, from the transcripts that
// are read already.
fn extra(
    root: &Path,
    (got, agents, pages): (&Prepared, &[columns::Agent], &[Page]),
    subs: &columns::Subagents,
    (landed, batches, lo): (&[(f64, Key)], &[Batch], f64),
    (holds, pools): (&[held::Hold], &[String]),
) -> beside::Extra {
    let keys: Vec<Key> = landed.iter().map(|(_, k)| k.clone()).collect();
    let ends: HashMap<Key, f64> = landed
        .iter()
        .map(|(t, k)| (k.clone(), top::end_of(batches, k, *t)))
        .collect();
    let read = turns::Read {
        calls: &subs.calls,
        tokens: &subs.tokens,
        session: &subs.session,
        models: &subs.models,
        // A page session logs as a main session, but its calls are not one's.
        paged: &pages.iter().map(|p| p.sid.clone()).collect(),
        warm: Some(warm::Warm {
            pools,
            timed: &subs.timed,
            landed: &keys,
        }),
    };
    let (turns, unbooked, models) = turns::of(&got.stream, agents, &read, (&ends, lo));
    let sizes = sized::sizes(root, &iso_of(got.window.0), &keys, pools);
    beside::Extra {
        bundles: beside::bundles(holds, landed, (&sizes, &turns)),
        sizes,
        turns,
        unbooked,
        models,
        trees: 0.0,
        hand_ins: handed::HandIns::default(),
        lint_reds: lints::Lints::default(),
        reuse: reuse::Reuse::default(),
        moves: Vec::new(),
        wakes: Vec::new(),
        load: None,
    }
}

// `karo-gate measure task-time`; `now` is the time that `--since <N>h` counts back from. `--since last` starts where the last report made
// with it ended, and moves that marker ([`asked`]).
#[must_use]
pub fn cli(args: &[String], projects: &Path, now: f64) -> Reply {
    let specs = [
        Spec::value("--since"),
        Spec::value("--until"),
        Spec::value("--feature"),
        Spec::value("--root"),
        Spec::value("--back"),
    ];
    let p = match parse_with(args, &specs, 0) {
        Ok(p) => p,
        Err(why) => return reply(String::new(), format!("usage: karo-gate measure task-time [--since 24h|last|ISO] [--until ISO] [--feature F] [--back 48h]\n{why}\n"), 2),
    };
    // GUESS, a knob: how far before the window the logs are read for the landed tasks' own time. Two days cover the start of most tasks,
    // and each hour read costs about 1.3 seconds.
    let back = p.text("--back", "48h");
    let back_h = back.strip_suffix('h').and_then(|n| n.parse::<f64>().ok());
    let Some(back_h) = back_h else {
        return reply(String::new(), format!("task-time: BACK={back}: <N>h\n"), 1);
    };
    let root = match given_root(p.text("--root", ".")) {
        Ok(root) => root,
        Err(said) => return said,
    };
    let root = root.as_path();
    let marker = asked::marker(root);
    let asked_last = p.text("--since", "24h") == "last";
    let (since, from) = match (asked_last, asked::last(&marker)) {
        (false, _) => (p.text("--since", "24h").to_owned(), String::new()),
        (true, Some(at)) => (at.clone(), format!("from the end of the last report, {at}")),
        (true, None) => (
            "24h".to_owned(),
            "no earlier report is recorded, so the last 24 hours".to_owned(),
        ),
    };
    let done = since_of(&since, now).and_then(|since| {
        run(
            root,
            (&since, p.text("--until", ""), back_h),
            p.text("--feature", ""),
            projects,
        )
    });
    match done {
        Ok((text, _)) if !asked_last => reply(text, String::new(), 0),
        // The marker moves only once the report is made, so that a failed one loses no time.
        Ok((text, end)) => {
            let until = iso_of(end);
            let said = format!(
                "SINCE=last: {from}, to {until}; the next `make task-time SINCE=last` starts there (the marker: {}).\n\n",
                marker.display()
            );
            match asked::mark(&marker, &until, &iso_of(now)) {
                Ok(()) => reply(format!("{said}{text}"), String::new(), 0),
                Err(why) => reply(
                    text,
                    format!(
                        "task-time: the marker {} was not written ({why}), so the next SINCE=last starts where this one did - make its \
                         directory writable, or ask again with SINCE={until}\n",
                        marker.display()
                    ),
                    1,
                ),
            }
        }
        Err(why) => reply(String::new(), format!("{why}\n"), 1),
    }
}

#[cfg(test)]
mod compare_tests;
#[cfg(test)]
mod cross_tests;
#[cfg(test)]
#[path = "task_time/memory_tests.rs"]
mod e2e;
#[cfg(test)]
mod headless_tests;
#[cfg(test)]
mod models_tests;
#[cfg(test)]
mod own_tests;
#[cfg(test)]
mod pool_tests;
#[cfg(test)]
mod sized_tests;
#[cfg(test)]
mod slots_tests;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod ticked_tests;
#[cfg(test)]
mod tier_tests;
#[cfg(test)]
mod turns_tests;
