// `make week-usage SINCE=<utc> [UNTIL=<utc>]`: how many points of the week's usage rose an hour in a stretch of time, from the usage log
// alone, its last line `NUMBER <points an hour> WORK <tasks finished>`.
//
// A READING counts at the moment it was read, not when its line was written, and none after UNTIL is used, so a past stretch gives what
// it gave then. Each week is followed apart, known by when it resets and given to the account that logged it most ([`super::owned`]), and
// the rises are added: a change of account or a reset hides no rise and makes none.
//
// A LOWER READING than the one before is one of two things. Two sessions, one holding an old figure, log turn about, for hours: such a
// figure is left out. Or the week was set back before its end, and what rises from there is new use. It is an old figure where the next
// reading, or one within [`TURNS_S`], stands nearer the level before the fall than the low one.
//
// UNKNOWN IS NEVER 0: with no reading in the stretch, or the last one [`OLD_S`] before its end, there is no `NUMBER` line and the exit is 1.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::path::Path;

use karo_gate_core::record::args::{parse_with, Spec};

use super::super::super::events::{fixed, ts};
use super::super::super::reply;
use super::super::super::shared::iso_of;
use super::super::sources::{hour_of, BUILDERS, HOUR};
use super::super::{log, secs, utc_of};
use super::{common_of, head, key_of, line, millions, read_at, text, Row, Week, SOURCES};
use crate::Reply;

// How long two sessions' figures may go between turns.
// PROCESS: GUESS (half an hour and an hour give every week of the log of 2026-12-19 to 12-28 the same rise)
const TURNS_S: f64 = 1800.0;
// How long before the end the last reading may stand, and before the start the one a rise is counted from without a word.
// PROCESS: GUESS (a working pool logs a line every few minutes)
const OLD_S: f64 = HOUR;
// Under how many hours the report warns of the whole points.
// PROCESS: GUESS (a point over 3 hours is a third of a point an hour, half of a week spread evenly)
const SHORT_H: f64 = 3.0;
// A week, in hours.
// PROCESS: NONE (the length of the weekly limit)
const WEEK_H: f64 = 168.0;

// One account's week as the stretch left it.
pub(super) struct Course<'a> {
    account: &'a str,
    resets: &'a str,
    // The level at the start of the stretch, and when it was last read; no moment where nothing was read before the stretch.
    from: (f64, Option<f64>),
    // Whether the week was under way with nothing read of it before the stretch.
    unseen: bool,
    // The level at the end, and when it was last read.
    to: (f64, f64),
    // Each rise in the stretch, at its moment.
    pub(super) rises: Vec<(f64, f64)>,
}

impl Course<'_> {
    fn risen(&self) -> f64 {
        added(self.rises.iter())
    }
}

// The points of `rises`; a sum of none is -0, and would be printed so.
fn added<'a>(rises: impl Iterator<Item = &'a (f64, f64)>) -> f64 {
    rises.fold(0.0, |sum, r| sum + r.1)
}

// Whether the reading at `i`, under `level`, is another session's old figure (this file's header).
fn old_figure(read: &[(f64, f64)], i: usize, level: f64) -> bool {
    let (at, low) = read[i];
    let after = read[i + 1..].iter().enumerate();
    after
        .take_while(|(n, r)| *n == 0 || r.0 <= at + TURNS_S)
        .any(|(_, r)| 2.0 * r.1 >= level + low)
}

// The week that resets at `resets`, from its readings `read`, each its moment and percentage, in order and none past the end; none where
// the stretch from `lo` holds no reading of it.
fn course<'a>(
    (account, resets): (&'a str, &'a str),
    read: &[(f64, f64)],
    lo: f64,
) -> Option<Course<'a>> {
    let inside = read.iter().position(|r| r.0 > lo)?;
    let begins = ts(resets).ok()? - WEEK_H * HOUR;
    let unseen = inside == 0 && begins < lo;
    // a week that began in the stretch began at 0
    let fresh = inside == 0 && !unseen;
    let mut level = if fresh { 0.0 } else { read[0].1 };
    let mut from = (level, None);
    let mut rises = Vec::new();
    for (i, (at, percent)) in read.iter().copied().enumerate() {
        if i == inside {
            from.0 = level;
        }
        if i < inside {
            from.1 = Some(at);
        } else if percent > level {
            rises.push((at, percent - level));
        }
        if percent >= level || !old_figure(read, i, level) {
            level = percent;
        }
    }
    Some(Course {
        account,
        resets,
        from,
        unseen,
        to: (level, read[read.len() - 1].0),
        rises,
    })
}

// Every week read in the stretch `lo` to `hi`, the one read last at the end.
pub(super) fn courses(rows: &[Row], (lo, hi): (f64, f64)) -> Vec<Course<'_>> {
    let mut weeks: BTreeMap<(&str, &str), Vec<(f64, f64)>> = BTreeMap::new();
    for (r, at) in read_at(rows).into_iter().filter(|(_, at)| *at <= hi) {
        let week = weeks.entry((r.account, r.resets)).or_default();
        week.push((at, r.percent));
    }
    let mut out: Vec<Course> = Vec::new();
    for (week, mut read) in weeks {
        // stable: of two readings at one moment the later written stands last
        read.sort_by(|a, b| a.0.total_cmp(&b.0));
        out.extend(course(week, &read, lo));
    }
    out.sort_by(|a, b| a.to.1.total_cmp(&b.to.1));
    out
}

// When each task of the stretch was finished.
pub(super) fn finished(rows: &[Row], span: (f64, f64)) -> Vec<f64> {
    named(rows, span).into_iter().map(|(at, _)| at).collect()
}

// Each task of the stretch, its feature and its ids joined by commas, and when it was finished: by its first line in the whole log, since a
// line is written again as its figures come and a task counts in one stretch alone.
pub(super) fn named(rows: &[Row], (lo, hi): (f64, f64)) -> Vec<(f64, (String, String))> {
    let own = rows.iter().filter(|r| !r.contains_key("after"));
    let lines = own.filter_map(|r| Some((ts(text(r, "utc")).ok()?, key_of(r)?)));
    let mut lines: Vec<_> = lines.collect();
    lines.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut seen = BTreeSet::new();
    lines.retain(|(_, key)| seen.insert(key.clone()));
    lines.retain(|(at, _)| *at > lo && *at <= hi);
    lines
}

// The weighted tokens of the hour's line `row`: the builders', and all others'; added to `all`.
fn tokens(all: &mut Week, row: &Row) -> [String; 2] {
    let (mut builders, mut others) = (0.0, 0.0);
    for name in SOURCES {
        let of = if name == BUILDERS {
            &mut builders
        } else {
            &mut others
        };
        *of += all.source(row, name);
    }
    [builders, others].map(millions)
}

// A line for each clock hour the stretch touches.
fn hours(out: &mut String, rows: &[Row], (lo, hi): (f64, f64), weeks: &[Course], tasks: &[f64]) {
    out.push_str(
        "Points and tasks are the stretch's alone, tokens the whole clock hour's, in millions weighted by price; `-` where the log has \
         no line for the hour. A rise stands at the hour it was read in.\n\n",
    );
    let columns = "hour,points risen,tasks finished,builders' tokens,all others' tokens";
    head(out, &columns.split(',').collect::<Vec<_>>());
    let mut all = Week::default();
    let mut hour = hour_of(lo);
    while hour < hi {
        // a moment on the hour closes the hour before it, as the stretch's own end does
        let within = |at: f64| at > hour && at <= hour + HOUR;
        let rises = weeks.iter().flat_map(|w| &w.rises);
        let points = fixed(added(rises.filter(|r| within(r.0))), 0);
        let done = tasks.iter().filter(|at| within(**at)).count();
        let at = utc_of(hour);
        let row = rows.iter().rfind(|r| text(r, "hour") == at);
        let none = || ["-", "-"].map(str::to_owned);
        let [builders, others] = row.map_or_else(none, |r| tokens(&mut all, r));
        line(out, &[at, points, done.to_string(), builders, others]);
        hour += HOUR;
    }
    all.name_unpriced(out);
    out.push('\n');
}

// What each week did, and what is not known of it.
fn told(out: &mut String, weeks: &[Course], lo: f64) {
    for w in weeks {
        let (from, to, risen) = (w.from.0, w.to.0, w.risen());
        let _ = writeln!(
            out,
            "{}: {from}% to {to}% of the week that resets {}, {risen} points risen.",
            w.account, w.resets
        );
        if w.unseen {
            out.push_str("  Nothing was read of it before the stretch: its rise is counted from its first reading.\n");
        }
        let old = w.from.1.filter(|at| *at < lo - OLD_S && risen > 0.0);
        if let Some(at) = old.map(iso_of) {
            let _ = writeln!(
                out,
                "  Last read before the stretch at {at}: some of its rise may be from before the stretch."
            );
        }
        if to < from + risen {
            out.push_str(
                "  It was set back in the stretch: what rose from there is counted too.\n",
            );
        }
    }
}

// The report of the log's `rows` over the stretch, and why it gives no number where it gives none.
fn render(rows: &[Row], (lo, hi): (f64, f64)) -> (String, Option<String>) {
    let weeks = courses(rows, (lo, hi));
    let tasks = finished(rows, (lo, hi));
    let mut out = format!(
        "# The week's usage, {} to {}\n\nThe whole account's, other projects' use with it, from the percentages in the usage log.\n\n",
        iso_of(lo),
        iso_of(hi)
    );
    hours(&mut out, rows, (lo, hi), &weeks, &tasks);
    told(&mut out, &weeks, lo);
    let Some(last) = weeks.last() else {
        let why = "the usage log holds no reading of the week in the stretch: its rise is unknown";
        return (out, Some(why.to_owned()));
    };
    if last.to.1 < hi - OLD_S {
        let at = iso_of(last.to.1);
        let why = format!("the last reading, at {at}, is over an hour before the end of the stretch: what rose after it is unknown");
        return (out, Some(why));
    }
    let span = (hi - lo) / HOUR;
    let rate = weeks.iter().map(Course::risen).sum::<f64>() / span;
    // a point for each week read
    let off = weeks.iter().map(|_| 1.0).sum::<f64>() / span;
    let _ = writeln!(
        out,
        "\n{} points an hour over {} hours, up to {} off either way: a percentage is read in whole points. A week spread evenly is {}.",
        fixed(rate, 2),
        fixed(span, 1),
        fixed(off, 2),
        fixed(100.0 / WEEK_H, 2)
    );
    if span < SHORT_H {
        let _ = writeln!(
            out,
            "WARNING: under {SHORT_H} hours, one point moves the rate much: ask for a longer stretch."
        );
    }
    let left = ts(last.resets).map_or(0.0, |t| t - hi) / HOUR;
    if left > 0.0 {
        let _ = writeln!(
            out,
            "At that rate {}'s week would stand at {}% when it resets, in {} hours.",
            last.account,
            fixed(last.to.0 + rate * left, 0),
            fixed(left, 1)
        );
    }
    let _ = writeln!(out, "NUMBER {} WORK {}", fixed(rate, 2), tasks.len());
    (out, None)
}

// A report's text over the stretch `lo` to `hi`, from the git common directory and the log's rows, and why it gives no number where it
// gives none.
pub(super) type Render<'a> = &'a dyn Fn(&Path, &[Row], (f64, f64)) -> (String, Option<String>);

fn run(
    root: &Path,
    (since, until): (&str, &str),
    now: f64,
    render: Render,
) -> Result<(String, Option<String>), String> {
    if since.is_empty() {
        return Err("SINCE=<utc> is wanted".to_owned());
    }
    let common = common_of(root)?;
    let hi = if until.is_empty() { now } else { ts(until)? };
    let lo = ts(since)?;
    if lo >= hi || hi > now {
        let (lo, hi) = (iso_of(lo), iso_of(hi));
        return Err(format!(
            "SINCE={lo} is not before UNTIL={hi}, or that is still to come"
        ));
    }
    Ok(render(&common, &log(&common), (lo, hi)))
}

// The command `name` over the stretch its `args` name, `--since <utc> [--until <utc>] [--root <tree>]`: exit 1 where `render` gives no
// number.
pub(super) fn stretch(name: &str, args: &[String], now: u64, render: Render) -> Reply {
    let specs = ["--since", "--until", "--root"].map(Spec::value);
    let failed = |out: String, why: String, code| reply(out, format!("{name}: {why}\n"), code);
    match parse_with(args, &specs, 0) {
        Ok(p) => {
            let ends = (p.text("--since", ""), p.text("--until", ""));
            let root = Path::new(p.text("--root", "."));
            match run(root, ends, secs(now), render) {
                Ok((out, None)) => reply(out, String::new(), 0),
                Ok((out, Some(why))) => failed(out, why, 1),
                Err(why) => failed(String::new(), why, 1),
            }
        }
        Err(why) => failed(String::new(), why, 2),
    }
}

// `karo-gate measure week-usage [--root <tree>] --since <utc> [--until <utc>]`.
// PROCESS: GM_ESCALATIONS_FILTERED.complaint_proved
#[must_use]
pub fn cli(args: &[String], now: u64) -> Reply {
    stretch("week-usage", args, now, &|_, rows, span| render(rows, span))
}

#[cfg(test)]
mod tests;
