// `make tasks-landed`: the figures most settings are judged by, over one window - the tasks landed an hour, in all and for each kind, and
// the minutes a compiled task takes - each beside how far it moves from one hour to the next by itself. The two sides of a trial are
// compared by `make how-sure`, which reads the same tasks.

use std::fmt::Write as _;
use std::path::Path;

use karo_gate_core::record::args::{parse_with, Parsed, Spec};

use super::how_sure::known::{cut, Figure, Period, TELLING_TASKS};
use super::how_sure::pool::{unpriced, HandIn};
use super::how_sure::sums::{middle, num, FEWEST};
use super::how_sure::{end, held, settings_moved, stamp};
use super::reply;
use crate::Reply;

#[cfg(test)]
mod tests;

const USAGE: &str =
    "usage: make tasks-landed [SINCE=<N>h|<ISO UTC>] [UNTIL=<N>h|<ISO UTC>] (default the last 24h)";

// PROCESS: NONE (a unit, no process decision)
const HOUR: f64 = 3600.0;
// The days before the window's end that the movement from hour to hour is read from. GUESS: a week holds each hour of the day.
// PROCESS: GUESS
const WEEK: f64 = 7.0 * 86_400.0;

// How far `figure` stands in one hour of `over` from the hour before it, the root of the mean square, over the pairs of hours in which no
// setting moved (`moved`, the times one did); the minutes over hours of [`TELLING_TASKS`] or more alone; none where fewer than [`FEWEST`] pairs tell.
fn hour_to_hour(over: Period, figure: Figure, all: &[HandIn], moved: &[f64]) -> Option<f64> {
    let hour = |from: f64| figure.over(&cut((from, from + HOUR), 1.0, figure, all), TELLING_TASKS);
    let mut squares = Vec::new();
    let mut from = over.0;
    while from + 2.0 * HOUR <= over.1 {
        let steady = !moved.iter().any(|t| (from..from + 2.0 * HOUR).contains(t));
        if let (true, Some(a), Some(b)) = (steady, hour(from), hour(from + HOUR)) {
            squares.push((b - a).powi(2));
        }
        from += HOUR;
    }
    (squares.len() >= FEWEST).then(|| (squares.iter().sum::<f64>() / num(squares.len())).sqrt())
}

fn table(root: &Path, p: &Parsed, now: f64) -> Result<String, String> {
    let from = end(p.text("--since", "24h"), now)?;
    let to = end(p.text("--until", "0h"), now)?;
    if from >= to || to > now {
        return Err("the window ends after its start and not after now".to_owned());
    }
    let week = (to - WEEK, to);
    let all = held(root, &[(from, to), week])?;
    let moved: Vec<f64> = settings_moved(root, week, "%ct")
        .lines()
        .filter_map(|l| l.parse().ok())
        .collect();
    let mut out = format!(
        "# Tasks landed (make tasks-landed)\n\n{} to {}, {:.1} hours\n\n\
         | figure | tasks | in the window | from one hour to the next | twice that |\n|---|---|---|---|---|\n",
        stamp(from),
        stamp(to),
        (to - from) / HOUR
    );
    for figure in Figure::EACH {
        let blocks = cut((from, to), (to - from) / HOUR, figure, &all);
        let tasks: usize = blocks.iter().map(|b| b.values.len()).sum();
        let shown = |v: Option<f64>| v.map_or_else(|| "-".to_owned(), |v| format!("{v:.1}"));
        let moves = hour_to_hour(week, figure, &all, &moved);
        let _ = writeln!(
            out,
            "| {} | {tasks} | {} | {} | {} |",
            figure.said(),
            shown(middle(&blocks, figure.middle())),
            shown(moves),
            shown(moves.map(|m| 2.0 * m))
        );
    }
    out += "\nFrom one hour to the next: how far neighboring hours of the week before the window's end stand apart, over those in which no \
            setting was moved, and for the minutes over those of 8 compiled tasks or more. A single hour that moves less than twice that has shown nothing.\nTwo sides of a trial are compared by \
            make how-sure MATTERS= BEFORE= AFTER= FIGURE=.\nResearch is the sessions the lane's runner started; one started by hand is in \
            no log and is not counted.\n";
    out += &unpriced(&all);
    Ok(out)
}

// `karo-gate measure tasks-landed [--since S] [--until U] [--root R]`.
#[must_use]
pub fn cli(args: &[String], now: f64) -> Reply {
    let specs = [
        Spec::value("--since"),
        Spec::value("--until"),
        Spec::value("--root"),
    ];
    let p = match parse_with(args, &specs, 0) {
        Ok(p) => p,
        Err(why) => return reply(String::new(), format!("{USAGE}\n{why}\n"), 2),
    };
    match table(Path::new(p.text("--root", ".")), &p, now) {
        Ok(text) => reply(text, String::new(), 0),
        Err(why) => reply(String::new(), format!("tasks-landed: {why}\n{USAGE}\n"), 1),
    }
}
