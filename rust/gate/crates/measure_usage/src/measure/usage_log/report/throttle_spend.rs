// `make throttle-spend SINCE=<utc> [UNTIL=<utc>]`: the weighted tokens this project spent in every six hours of builders' work, its last
// line `NUMBER <millions in six builder-hours> WORK <tasks finished in six builder-hours>`.
//
// WHY BESIDE `make token-spend` AND `make week-usage`: each of those is a rate by the clock, which idle hours lower with no task made
// cheaper. Here all that was spent, whoever spent it, is over the hours that code builders were at work ([`karo_lane_facts::at_work`]), so an
// idle hour adds nothing below the line, and what was spent in it raises the figure. No hour is chosen as a busy one: before the GM's
// second complaint the pool held 3 to 5 builders and they took it for full throttle.
//
// SIX is the GM's word for full throttle and is fixed. The builder count in force has no part, or lowering it would move the figure.
//
// LIGHT BUILDERS' tokens are in the figure and their hours are not: the hour lines do not tell their tokens from the others'.
//
// THE WORK is a pace as well, so that builders who are slow or wait cannot make the figure good.
//
// UNKNOWN IS NEVER 0: with no whole hour, one the log has no line for, one from which builders' transcripts are deleted, or too few
// builder-hours ([`FEW_H`]), there is no `NUMBER` line and the exit is 1.

use std::fmt::Write as _;
use std::path::Path;

use karo_lane_facts::at_work::{read, seconds, Read, Stay};

use super::super::super::events::fixed;
use super::super::super::shared::iso_of;
use super::super::sources::{COORDINATOR, HOUR};
use super::super::{secs, utc_of};
use super::rate::{finished, stretch};
use super::token_spend::{lines, unlogged, weight, whole, NO_HOUR};
use super::{by_source, float, head, line, millions, share, Row, Week, BASE};
use crate::Reply;

// The builders at work at full throttle.
// PROCESS: NONE (the GM, 2026-12-29: "six builders running", what they consider full throttle)
const FULL: f64 = 6.0;
// Under how many builder-hours no number is given.
// PROCESS: GUESS (two hours of six builders: a task takes under two hours, so fewer hold mostly parts of tasks)
const FEW_H: f64 = 12.0;
// Under how many builders at work on average an hour is one with hardly a builder.
// PROCESS: GUESS (one: such an hour holds less than a builder's work)
const IDLE: f64 = 1.0;

// What the hours with hardly a builder at work held.
#[derive(Default)]
struct Idle {
    hours: usize,
    all: f64,
    coordinator: f64,
}

// Of `sum` million weighted tokens over `hours` builder-hours, those in [`FULL`] of them.
fn in_six(sum: f64, hours: f64) -> f64 {
    sum / hours * FULL
}

// The report of the log's `rows` over the stretch at `now`, the builders `read`, and why it gives no number where it gives
// none.
fn render(
    rows: &[Row],
    read: Read,
    (since, until): (f64, f64),
    now: f64,
) -> (String, Option<String>) {
    let (lo, hi) = whole((since, until), now);
    let mut out = format!(
        "# The tokens spent in six builder-hours, {} to {}\n\nIn millions weighted by price, a fresh token of {BASE} the unit.\n\n",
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
    let (light, code): (Vec<Stay>, Vec<Stay>) = read.stays.into_iter().partition(Stay::light);
    let held = lines(rows);
    let tasks = finished(rows, (lo, hi));
    let (mut all, mut idle) = (Week::default(), Idle::default());
    let mut total = 0.0;
    head(
        &mut out,
        &["hour", "tokens", "builders at work", "tasks finished"],
    );
    let mut hour = lo;
    while hour < hi {
        let span = (hour, hour + HOUR);
        let at = utc_of(hour);
        let working = seconds(&code, span) / HOUR;
        let done = tasks.iter().filter(|t| **t > span.0 && **t <= span.1);
        let done = done.count().to_string();
        let cell = if let Some(row) = held.get(at.as_str()) {
            let own = weight(&mut all, row);
            total += own;
            if working < IDLE {
                idle.hours += 1;
                idle.all += own;
                idle.coordinator += Week::default().source(row, COORDINATOR);
            }
            millions(own)
        } else {
            all.missing.push(at.clone());
            "-".to_owned()
        };
        // before the transcripts still kept nobody can say who was at work
        let working = if hour < read.since {
            "-".to_owned()
        } else {
            fixed(working, 1)
        };
        line(&mut out, &[at, cell, working, done]);
        hour += HOUR;
    }
    by_source(&mut out, &all);
    all.name_unpriced(&mut out);
    if !all.missing.is_empty() {
        return (out, Some(unlogged(&all.missing)));
    }
    if lo < read.since {
        let why = format!(
            "the builders' transcripts are kept whole from {} alone, so who was at work before is unknown: ask for a later stretch",
            iso_of(read.since)
        );
        return (out, Some(why));
    }
    let hours = seconds(&code, (lo, hi)) / HOUR;
    let _ = writeln!(
        out,
        "Code builders were at work {} hours, light builders {}: the light ones' tokens are in the figure and their hours are not. A \
         builder that a session ran as its own helper is in neither.",
        fixed(hours, 1),
        fixed(seconds(&light, (lo, hi)) / HOUR, 1)
    );
    if hours < FEW_H {
        let why = format!(
            "code builders were at work {} hours in all, under the {FEW_H} a figure is read from: ask for a longer stretch",
            fixed(hours, 1)
        );
        return (out, Some(why));
    }
    let figure = in_six(total, hours);
    let _ = writeln!(
        out,
        "{} hours had under {IDLE} builder at work on average. What was spent in them makes {} of the figure's {} ({}), the \
         coordinating session's own {} ({}).",
        idle.hours,
        millions(in_six(idle.all, hours)),
        millions(figure),
        share(idle.all, total),
        millions(in_six(idle.coordinator, hours)),
        share(idle.coordinator, total)
    );
    let done = i64::try_from(tasks.len()).map_or(0.0, float);
    let _ = writeln!(
        out,
        "NUMBER {} WORK {}",
        millions(figure),
        fixed(in_six(done, hours), 1)
    );
    (out, None)
}

// `karo-gate measure throttle-spend [--root <tree>] --since <utc> [--until <utc>]`, the home directory `home`.
// PROCESS: GM_ESCALATIONS_FILTERED.complaint_proved
#[must_use]
pub fn cli(args: &[String], now: u64, home: &Path) -> Reply {
    stretch("throttle-spend", args, now, &|common, rows, span| {
        let builders = read(common, &home.join(".claude/projects"));
        render(rows, builders, span, secs(now))
    })
}

#[cfg(test)]
mod tests;
