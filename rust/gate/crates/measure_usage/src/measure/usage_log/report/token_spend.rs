// `make token-spend SINCE=<utc> [UNTIL=<utc>]`: the tokens this project spent an hour in a stretch of time, weighted by price, from the
// usage log's hour lines ([`super::super::sources`]), its last line `NUMBER <millions an hour> WORK <tasks finished>`.
//
// WHOEVER PAID: an hour line holds what the transcripts say was used, a login's and an API key's alike, so work moved from one account to
// another moves no figure here. `make week-usage` reads the percentage of a login's week, which a key's tokens never raise.
//
// WHOLE HOURS ALONE: a line is a clock hour's, so the hours, tokens and tasks counted are those of the hours wholly in the stretch and
// finished. UNKNOWN IS NEVER 0: with no such hour, or one the log has no line for, there is no `NUMBER` line and the exit is 1.
//
// BUILDERS ON A KEY: the starts that two records name, the lane's launches with an `account` and [`STARTS`], which a launcher made by
// hand wrote. No hour line says what a key paid, so the starts are told and their tokens are not.
//
// A POINT OF THE WEEK, for whoever sets a bar: the weighted tokens of each day over the points the week rose in it. Hours in which a
// builder may have run on a key are left out, since their tokens raise no point.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::Path;

use l7r_lane_facts::launched;
use serde_json::Value;

use super::super::super::events::ts;
use super::super::super::shared::iso_of;
use super::super::after::QUIET_S;
use super::super::sources::{hour_of, HOUR};
use super::super::{secs, utc_of};
use super::rate::{courses, finished, stretch};
use super::{by_source, head, line, millions, text, Row, Week, BASE, FILL, SOURCES};
use crate::Reply;

// The starts on a key that a launcher made by hand recorded, under the home directory: `<utc> <account> <tree>` a line.
const STARTS: &str = ".config/l7r/key-starts.log";
// How many hours after a start on a key a builder may still run on it.
// PROCESS: GUESS (few builders' tasks take over two hours)
const KEYED_H: f64 = 3.0;
// How many days before the end of the stretch the tokens a point are read over.
// PROCESS: GUESS (a week and a half, so that one week's reset leaves the rest)
const DAYS: u32 = 10;
// Under how many points a day tells no ratio.
// PROCESS: GUESS (a percentage is read in whole points, so one of ten is a tenth off)
const FEW: f64 = 10.0;
// A day, in seconds.
// PROCESS: NONE (a unit, no process decision)
const DAY: f64 = 24.0 * HOUR;
// What spends and is in no hour line, as it was looked for on 2026-12-28.
const LEFT_OUT: &str = "In no figure here: a short read of `claude -p` stopped at its time limit, or made before S2735 landed, since \
                        none was kept till then, and other projects' sessions, which raise the week's percentage too.\n";

// A start on a key: its moment and its account.
type Start = (f64, String);

// The starts on a key that both records name.
fn starts(common: &Path, home: &Path) -> Vec<Start> {
    let read = |path: &Path| std::fs::read_to_string(path).unwrap_or_default();
    let by_hand = read(&home.join(STARTS));
    let by_hand = by_hand.lines().filter_map(|l| {
        let mut words = l.split_whitespace();
        Some((ts(words.next()?).ok()?, words.next()?.to_owned()))
    });
    let lane = read(&launched::path(common));
    let lane = lane.lines().filter_map(|l| {
        let row: Value = serde_json::from_str(l).ok()?;
        let account = row["account"].as_str()?.to_owned();
        Some((ts(row["utc"].as_str()?).ok()?, account))
    });
    by_hand.chain(lane).collect()
}

// The weight of every source in the hour's line `row`, added to `all`.
pub(super) fn weight(all: &mut Week, row: &Row) -> f64 {
    let each = SOURCES.map(|name| all.source(row, name));
    each.iter().sum()
}

// The hour lines by the hour's start, a rewritten hour's last.
pub(super) fn lines(rows: &[Row]) -> BTreeMap<&str, &Row> {
    let held = rows.iter().filter(|r| r.contains_key("hour"));
    held.map(|r| (text(r, "hour"), r)).collect()
}

// The starts on a key in the hours `lo` to `hi`, by account.
fn on_key(out: &mut String, starts: &[Start], (lo, hi): (f64, f64)) {
    let mut by: BTreeMap<&str, usize> = BTreeMap::new();
    for (_, account) in starts.iter().filter(|s| s.0 >= lo && s.0 < hi) {
        *by.entry(account).or_default() += 1;
    }
    if by.is_empty() {
        out.push_str("No builder's start on an API key is recorded in these hours.\n");
        return;
    }
    let by: Vec<String> = by.iter().map(|(a, n)| format!("{n} on {a}'s")).collect();
    let _ = writeln!(
        out,
        "Builders started on an API key in these hours: {}. The figures above hold their tokens; the log does not say which they are.",
        by.join(", ")
    );
}

// The tokens a point of the week went with, on each of the last [`DAYS`] whole days before `hi`.
fn a_point(out: &mut String, rows: &[Row], starts: &[Start], hi: f64) {
    let held = lines(rows);
    let end = (hi / DAY).floor() * DAY;
    let mut each = Vec::new();
    for back in 1..=DAYS {
        let from = end - f64::from(back) * DAY;
        let weeks = courses(rows, (from, from + DAY));
        let (mut tokens, mut points) = (0.0, 0.0);
        for n in 0..24_u32 {
            let hour = from + f64::from(n) * HOUR;
            let keyed = |s: &Start| s.0 < hour + HOUR && s.0 > hour - KEYED_H * HOUR;
            let row = held.get(utc_of(hour).as_str());
            let Some(row) = row.filter(|_| !starts.iter().any(keyed)) else {
                continue;
            };
            tokens += weight(&mut Week::default(), row);
            let rises = weeks.iter().flat_map(|w| &w.rises);
            let rises = rises.filter(|r| r.0 > hour && r.0 <= hour + HOUR);
            points += rises.map(|r| r.1).sum::<f64>();
        }
        if points >= FEW {
            each.push((tokens / points, utc_of(from)[..10].to_owned()));
        }
    }
    each.sort_by(|a, b| a.0.total_cmp(&b.0));
    let (Some(least), Some(most)) = (each.first(), each.last()) else {
        let _ = writeln!(
            out,
            "No day of the {DAYS} before tells how many tokens a point of the week goes with."
        );
        return;
    };
    // of an even number of days, the two in the middle halved
    let n = each.len();
    let middle = f64::midpoint(each[(n - 1) / 2].0, each[n / 2].0);
    let _ = writeln!(
        out,
        "A point of the week went with {} million weighted tokens in the middle of {} days, from {} ({}) to {} ({}): days of the last \
         {DAYS} with {FEW} points or more, hours with builders on a key left out. Other projects raise points too, and their tokens are \
         not here.",
        millions(middle),
        n,
        millions(least.0),
        least.1,
        millions(most.0),
        most.1
    );
}

// Why no number is given of a stretch with no whole hour.
pub(super) const NO_HOUR: &str =
    "no whole finished hour lies in the stretch: the log's lines are whole clock hours'";

// The whole finished hours of the stretch at `now`, from the first's start to the last's end; none lies in it where the two are not in
// that order. An hour is in the log only once it is over and quiet.
pub(super) fn whole((since, until): (f64, f64), now: f64) -> (f64, f64) {
    let lo = (since / HOUR).ceil() * HOUR;
    (lo, hour_of(until.min(now - QUIET_S)))
}

// Why no number is given where the log has no line for the hours `missing`.
pub(super) fn unlogged(missing: &[String]) -> String {
    let missing = missing.join(", ");
    format!("the usage log has no line for {missing}, so what was spent is unknown ({FILL})")
}

// The report of the log's `rows` over the stretch at `now`, and why it gives no number where it gives none.
fn render(
    rows: &[Row],
    starts: &[Start],
    (since, until): (f64, f64),
    now: f64,
) -> (String, Option<String>) {
    let (lo, hi) = whole((since, until), now);
    let mut out = format!(
        "# The tokens spent, {} to {}\n\nIn millions weighted by price, a fresh token of {BASE} the unit, whichever account or API key \
         paid.\n\n",
        iso_of(since),
        iso_of(until)
    );
    if lo >= hi {
        return (out, Some(NO_HOUR.to_owned()));
    }
    let _ = writeln!(
        out,
        "Counted: the whole finished hours {} to {}. What of the stretch lies outside them is in no figure.\n",
        iso_of(lo),
        iso_of(hi)
    );
    let held = lines(rows);
    let tasks = finished(rows, (lo, hi));
    let mut all = Week::default();
    let mut total = 0.0;
    head(&mut out, &["hour", "tokens", "tasks finished"]);
    let mut hour = lo;
    while hour < hi {
        let at = utc_of(hour);
        let done = tasks.iter().filter(|t| **t > hour && **t <= hour + HOUR);
        let done = done.count().to_string();
        let cell = if let Some(row) = held.get(at.as_str()) {
            let own = weight(&mut all, row);
            total += own;
            millions(own)
        } else {
            all.missing.push(at.clone());
            "-".to_owned()
        };
        line(&mut out, &[at, cell, done]);
        hour += HOUR;
    }
    by_source(&mut out, &all);
    on_key(&mut out, starts, (lo, hi));
    a_point(&mut out, rows, starts, hi);
    if !all.unpriced.is_empty() {
        let named: Vec<&str> = all.unpriced.iter().map(String::as_str).collect();
        let named = named.join(", ");
        let _ = writeln!(out, "No price is known for {named}: weighed as {BASE}.");
    }
    out.push_str(LEFT_OUT);
    if !all.missing.is_empty() {
        return (out, Some(unlogged(&all.missing)));
    }
    let rate = millions(total / ((hi - lo) / HOUR));
    let _ = writeln!(out, "NUMBER {rate} WORK {}", tasks.len());
    (out, None)
}

// `l7r-gate measure token-spend [--root <tree>] --since <utc> [--until <utc>]`, the home directory `home`.
// PROCESS: GM_ESCALATIONS_FILTERED.complaint_proved
#[must_use]
pub fn cli(args: &[String], now: u64, home: &Path) -> Reply {
    stretch("token-spend", args, now, &|common, rows, span| {
        render(rows, &starts(common, home), span, secs(now))
    })
}

#[cfg(test)]
mod tests;
