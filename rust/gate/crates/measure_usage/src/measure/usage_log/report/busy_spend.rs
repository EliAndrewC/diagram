// `make busy-spend SINCE=<utc> [UNTIL=<utc>]`: the weighted tokens this project spent an hour in the six busiest clock hours of a stretch, its
// last line `NUMBER <millions an hour in those six> WORK <tasks an hour>`.
//
// WHY BESIDE the other three (`make week-usage`, `token-spend`, `throttle-spend`): idle hours lower the first two, and builders that sit
// waiting lower the third. Here the hours are ranked by their tokens alone, so neither moves the figure.
//
// THE WORK is a pace over the whole stretch, not the six hours alone, so that a pool made slow to lower its busiest hours shows it. It is the
// lesser of two: the tasks finished an hour, and the lines they changed an hour over [`A_TASK`]. A task cut into pieces raises the first
// alone, lines padded raise the second alone.
//
// LINES are those of code and tests in the tasks' own commits, a commit of several tasks counted once, in the hour the first of them was
// finished. A TASK THAT CHANGES DOCUMENTS ALONE is a task of the first pace and brings no line to the second. A repair of `main` or of
// a batch is no task here, though the other three reports count it.
//
// UNKNOWN IS NEVER 0: with too few whole hours, one the log has no line for, or a task whose commits are not found, there is no `NUMBER`
// line and the exit is 1.

use std::collections::BTreeSet;
use std::fmt::Write as _;
use std::path::Path;

use super::super::super::events::fixed;
use super::super::super::shared::iso_of;
use super::super::sources::HOUR;
use super::super::{secs, utc_of};
use super::rate::{named, stretch};
use super::token_spend::{lines, unlogged, weight, whole, NO_HOUR};
use super::{by_source, float, head, line, millions, Row, Week, BASE};
use crate::Reply;

// How many of the busiest hours the figure is the mean of.
// PROCESS: GUESS (a working day holds as many at full throttle, and one odd hour moves the mean by a sixth)
const BUSIEST: usize = 6;
// The lines a task changed on average, those of documents alone among them, over 2026-12-25T00:00Z to 2026-12-28T00:00Z, as this report
// printed it on 2026-12-29, 18 tasks left out whose commits are not found. The mean and not the middle task's lines, 179.5 of those that
// changed any: a few large tasks bring most of the lines, so over the middle cutting tasks up raised WORK by two thirds. Never read afresh:
// a mean that moved with the tasks would let small ones pass for whole ones.
// PROCESS: GUESS (three days before the GM's first complaint of the week's usage)
const A_TASK: f64 = 329.0;
// How long before the stretch a task's commits are looked for.
// PROCESS: GUESS (a day, as `make pace` looks back)
const BACK_S: f64 = 24.0 * HOUR;
// The feature that the log's lines give a repair of `main`.
const MAIN: &str = "main";

// A task: its feature and its ids.
type Key = (String, Vec<String>);
// Each task's commits with the lines each changed, none for a task whose commits are not found (`l7r_gate_pace`'s `changed`).
type Commits = Result<Vec<Option<Vec<(String, usize)>>>, String>;
// What finds them in the clone whose git directory is given, since a moment.
pub type Changed<'a> = &'a dyn Fn(&Path, &str, &[Key]) -> Commits;

// A finished hour: when it began, its line of the log, its tasks, and the lines they changed.
struct Hour<'a> {
    at: String,
    row: Option<&'a Row>,
    tokens: f64,
    tasks: usize,
    lines: usize,
    // a task whose commits are not found was finished in it
    unread: bool,
    busiest: bool,
}

fn count(n: usize) -> f64 {
    i64::try_from(n).map_or(0.0, float)
}

// The tasks of the hours `span`, each with when it was finished, and how many repairs were left out.
fn tasks_in(rows: &[Row], span: (f64, f64)) -> (Vec<(f64, Key)>, usize) {
    let every = named(rows, span).into_iter().map(|(at, (feature, ids))| {
        let ids: Vec<String> = ids.split(',').map(str::to_owned).collect();
        (at, (feature, ids))
    });
    // a batch's fix-up names each task with its feature
    let repair =
        |(feature, ids): &Key| feature.as_str() == MAIN || ids.iter().all(|t| t.contains(':'));
    let (repairs, tasks): (Vec<_>, Vec<_>) = every.partition(|(_, key)| repair(key));
    (tasks, repairs.len())
}

// Both paces, the lesser marked, and that one.
fn paces(out: &mut String, tasks: usize, lines: usize, hours: f64) -> f64 {
    let by_tasks = count(tasks) / hours;
    let by_lines = count(lines) / hours / A_TASK;
    let lesser = by_tasks.min(by_lines);
    let mark = |own: f64| if own > lesser { "" } else { " <- the lesser" };
    let _ = writeln!(
        out,
        "By tasks: {} an hour, {tasks} finished in {hours} hours.{}\nBy lines: {} an hour, {lines} changed in those hours at {A_TASK} a \
         task.{}",
        fixed(by_tasks, 1),
        mark(by_tasks),
        fixed(by_lines, 1),
        mark(by_lines)
    );
    lesser
}

// The report of the log's `rows` over the stretch at `now`, `changed` finding the tasks' commits, and why it gives no number where it
// gives none.
fn render(
    rows: &[Row],
    changed: &dyn Fn(&str, &[Key]) -> Commits,
    (since, until): (f64, f64),
    now: f64,
) -> (String, Option<String>) {
    let (lo, hi) = whole((since, until), now);
    let mut out = format!(
        "# The tokens spent in the {BUSIEST} busiest hours, {} to {}\n\nIn millions weighted by price, a fresh token of {BASE} the unit, \
         whichever account or API key paid.\n\n",
        iso_of(since),
        iso_of(until)
    );
    if lo >= hi {
        return (out, Some(NO_HOUR.to_owned()));
    }
    let _ = writeln!(
        out,
        "Counted: the whole finished hours {} to {}.\n",
        iso_of(lo),
        iso_of(hi)
    );
    let (tasks, repairs) = tasks_in(rows, (lo, hi));
    let keys: Vec<Key> = tasks.iter().map(|t| t.1.clone()).collect();
    let commits = match changed(&iso_of(lo - BACK_S), &keys) {
        Ok(commits) => commits,
        Err(why) => {
            return (
                out,
                Some(format!("the tasks' commits cannot be read: {why}")),
            )
        }
    };
    let held = lines(rows);
    let (mut seen, mut unread) = (BTreeSet::new(), Vec::new());
    let (mut known, mut documents) = (0, 0);
    let mut hours = Vec::new();
    let mut start = lo;
    while start < hi {
        let at = utc_of(start);
        let row = held.get(at.as_str()).copied();
        let mut hour = Hour {
            tokens: row.map_or(0.0, |r| weight(&mut Week::default(), r)),
            at,
            row,
            tasks: 0,
            lines: 0,
            unread: false,
            busiest: false,
        };
        let within = |at: f64| at > start && at <= start + HOUR;
        for ((_, (feature, ids)), own) in tasks.iter().zip(&commits).filter(|(t, _)| within(t.0)) {
            hour.tasks += 1;
            if let Some(own) = own {
                known += 1;
                documents += usize::from(own.iter().all(|c| c.1 == 0));
                let new = own.iter().filter(|c| seen.insert(c.0.as_str()));
                hour.lines += new.map(|c| c.1).sum::<usize>();
            } else {
                hour.unread = true;
                unread.push(format!("{feature} {}", ids.join(",")));
            }
        }
        hours.push(hour);
        start += HOUR;
    }

    let mut ranked: Vec<&mut Hour> = hours.iter_mut().filter(|h| h.row.is_some()).collect();
    ranked.sort_by(|a, b| b.tokens.total_cmp(&a.tokens));
    for hour in ranked.into_iter().take(BUSIEST) {
        hour.busiest = true;
    }
    let columns = [
        "hour",
        "tokens",
        "tasks finished",
        "lines changed",
        "one of the busiest",
    ];
    head(&mut out, &columns);
    let (mut six, mut all) = (Week::default(), Week::default());
    let mut total = 0.0;
    for h in &hours {
        if let Some(row) = h.row.filter(|_| h.busiest) {
            total += weight(&mut six, row);
        }
        let told = |known: bool, cell: String| if known { cell } else { "-".to_owned() };
        let cells = [
            h.at.clone(),
            told(h.row.is_some(), millions(h.tokens)),
            h.tasks.to_string(),
            told(!h.unread, h.lines.to_string()),
            if h.busiest { "yes" } else { "" }.to_owned(),
        ];
        line(&mut out, &cells);
        // for the models no price is known for
        h.row.map(|r| weight(&mut all, r));
    }
    by_source(&mut out, &six);
    let changed: usize = hours.iter().map(|h| h.lines).sum();
    let _ = writeln!(
        out,
        "{documents} of the tasks changed no line of code or tests: each counts as a task and brings no line. The {known} tasks whose \
         commits are found changed {} lines each on average. Left out as no tasks: {repairs} repairs of `main` or of a batch.",
        fixed(count(changed) / count(known.max(1)), 0)
    );
    if !all.unpriced.is_empty() {
        let named: Vec<&str> = all.unpriced.iter().map(String::as_str).collect();
        let named = named.join(", ");
        let _ = writeln!(out, "No price is known for {named}: weighed as {BASE}.");
    }
    let missing = hours.iter().filter(|h| h.row.is_none());
    let missing: Vec<String> = missing.map(|h| h.at.clone()).collect();
    if !missing.is_empty() {
        return (out, Some(unlogged(&missing)));
    }
    if hours.len() < BUSIEST {
        let why = format!(
            "{} whole finished hours lie in the stretch, under the {BUSIEST} the figure is the mean of: ask for a longer one",
            hours.len()
        );
        return (out, Some(why));
    }
    if !unread.is_empty() {
        let why = format!(
            "no commit is found of {}, so the lines changed are unknown",
            unread.join("; ")
        );
        return (out, Some(why));
    }
    let work = paces(&mut out, tasks.len(), changed, count(hours.len()));
    let _ = writeln!(
        out,
        "NUMBER {} WORK {}",
        millions(total / count(BUSIEST)),
        fixed(work, 1)
    );
    (out, None)
}

// `l7r-gate measure busy-spend [--root <tree>] --since <utc> [--until <utc>]`, `changed` finding the tasks' commits.
// PROCESS: GM_ESCALATIONS_FILTERED.complaint_proved
#[must_use]
pub fn cli(args: &[String], now: u64, changed: Changed) -> Reply {
    stretch("busy-spend", args, now, &|common, rows, span| {
        let changed = |since: &str, tasks: &[Key]| changed(common, since, tasks);
        render(rows, &changed, span, secs(now))
    })
}

#[cfg(test)]
mod tests;
