// WHETHER A CLOSED SPEED TASK LOWERED ITS FIGURE. The task named one as it was filed (the field `figure` of its header, `make task-add FIGURE=`);
// the first look that sees it closed on `develop` writes it in its row, under `closed`, and the looks after are held against those before. That
// one is held to neither side: it landed within that look's hours, and some of their tasks were finished with it in place (S2475). Where the figure has not fallen, or can be read no more, the task is named to the look's reader, whether or not the figure is past its limit and whether or not a
// look had named the task: it stands in the row under `mends`, and under `past` as a figure does, by which the runner starts the reader and the
// reader's answer is taken.
//
// A task is judged once, `judged` in the row, at the [`AFTER`]th look that has the figure: a figure that rises later is its limit's to find.
// PROCESS: TARGET_TIME_RATCHETED.finished_tasks_looked_at

use std::path::Path;
use std::process::Command;

use karo_gate_core::scatter;
use karo_lane_facts::figure::{FIELD, LIMITS};
use serde_json::{json, Value};

use super::answers::is_id;
use super::figures::EACH;
use super::limits::Limit;
use super::minutes;
use super::{promotion, refused, slower, turns};

// The looks after a task is closed that its figure is judged by: a day of them.
// PROCESS: GUESS
const AFTER: usize = 6;
// The looks after which one is named though fewer had its figure: a week of them.
// PROCESS: GUESS
const LONGEST: usize = 42;
// The looks that they are held against: two days of them.
// PROCESS: GUESS
const BEFORE: usize = 12;
// The share of what it was that a figure must be under to have fallen, so that a chance of a few hundredths is no mend.
// PROCESS: GUESS
const FALLEN: f64 = 0.9;
// The lines a task's header has at most.
// PROCESS: TASK_IS_ITS_OWN_FILE.header_fields_read
const HEADER: usize = 40;

// `figure` in the look `row`: its sum over the tasks finished and how many those were, for the ratio [`EACH`] and the minutes of one size of change those that have it; the session's
// turns an hour or the crates grown slow, and one; or one of
// promotion's two over all its changes and how many those were, so that a look with few changes weighs little.
#[must_use]
pub fn of(row: &Value, figure: &str) -> Option<(f64, f64)> {
    if figure == turns::NAME {
        return Some((row["turns"]["rate"].as_f64()?, 1.0));
    }
    if figure == slower::NAME {
        return Some((row["tests"]["slower"].as_f64()?, 1.0));
    }
    if figure == refused::NAME {
        return Some((row["refused"]["old"].as_f64()?, 1.0));
    }
    if let Some(changes) = promotion::over(figure) {
        let (each, n) = (&row["promotion"][figure], &row["promotion"][changes]);
        let n = n.as_f64()?;
        return Some((each.as_f64()? * n, n));
    }
    let n = u32::try_from(each(row, figure)?.len()).ok()?;
    Some((row["totals"][figure].as_f64()?, f64::from(n)))
}

// `figure` of each finished task in the look `row` that [`of`] counts.
fn each(row: &Value, figure: &str) -> Option<Vec<f64>> {
    let tasks = row["tasks"].as_array()?.iter();
    // a task without a sum has none of it, but one without a ratio says nothing of it
    let some = figure == EACH || minutes::sized(figure);
    let has = |t: &&Value| !some || t["figures"][figure].is_number();
    let value = |t: &Value| t["figures"][figure].as_f64().unwrap_or_default();
    Some(tasks.filter(has).map(value).collect())
}

// The standard error of a task's mean `figure` in the look `row`.
#[must_use]
pub fn error(row: &Value, figure: &str) -> Option<f64> {
    scatter::mean(&each(row, figure)?)
}

// `figure` a task, an hour or a change, over all of `looks`; none where no one of them has it.
fn mean<'a>(looks: impl Iterator<Item = &'a Value>, figure: &str) -> Option<f64> {
    let (sum, n) = looks
        .filter_map(|r| of(r, figure))
        .fold((0.0, 0.0), |(a, b), (x, y)| (a + x, b + y));
    (n > 0.0).then(|| sum / n)
}

// The tasks closed on `develop` whose header names a figure, each with it. One that says `none: <why>` is left out, and one withdrawn, which mended nothing.
fn closed(common: &Path) -> Result<Vec<(String, String)>, String> {
    let words = ["grep", "-n", "-E", "^(figure|verify): ", "develop", "--"];
    let places = ["specs/closed", ":(glob)specs/open/**/closed/**"];
    let mut git = Command::new("git");
    git.arg("-C").arg(common).args(words).args(places);
    let out = karo_os::spawn::output(&mut git).map_err(|e| format!("git: {e}"))?;
    let why = String::from_utf8_lossy(&out.stderr).trim().to_owned();
    // with no such line it ends on 1 and says nothing
    if !out.status.success() && !why.is_empty() {
        return Err(format!("git grep: {why}"));
    }
    let text = String::from_utf8_lossy(&out.stdout);
    let mut found: Vec<(String, String)> = Vec::new();
    let mut withdrawn: Vec<String> = Vec::new();
    for l in text.lines() {
        // develop:<path>:<line>:<field>: <value>
        let mut parts = l.splitn(5, ':').skip(1);
        let mut part = || parts.next().unwrap_or_default().trim();
        let (path, line, field, value) = (part(), part(), part(), part());
        let id = path.rsplit('/').next().and_then(|f| f.strip_suffix(".md"));
        let Some(id) = id.filter(|i| is_id(i)) else {
            continue;
        };
        if line.parse::<usize>().map_or(true, |n| n > HEADER) {
            continue;
        }
        if field == FIELD && !value.starts_with("none") {
            found.push((id.to_owned(), value.to_owned()));
        } else if value.contains("Withdrawn ") {
            withdrawn.push(id.to_owned());
        }
    }
    found.retain(|(id, _)| !withdrawn.contains(id));
    Ok(found)
}

// Names `task`, whose `figure` was `was` and is `is`, to the reader of the look `row`; both none where no look can say.
fn name(row: &mut Value, (task, figure): (&str, &str), (was, is): (Option<f64>, Option<f64>)) {
    row["mends"][task] = json!({"figure": figure, "before": was, "after": is});
    row["past"][task] = json!(0);
}

// Writes into the look `row` the speed tasks it is the first to see closed, and judges those whose looks are up; `before` the rows before it. One
// whose figure is no more, or that no [`AFTER`] looks of [`LONGEST`] had, is named too, or it would wait for good with nobody told.
//
// # Errors
// Git's own words.
pub fn judge(
    common: &Path,
    row: &mut Value,
    limits: &[Limit],
    before: &[Value],
) -> Result<(), String> {
    let looks: Vec<&Value> = before.iter().filter(|r| r["utc"].is_string()).collect();
    for (task, figure) in closed(common)? {
        if looks.iter().any(|r| r["judged"][&task].is_boolean()) {
            continue;
        }
        let of_it = (task.as_str(), figure.as_str());
        let at = looks.iter().position(|r| r["closed"][&task].is_string());
        if at.is_none() {
            row["closed"][&task] = json!(figure);
        }
        if !limits.iter().any(|l| l.name == figure) {
            row["judged"][&task] = json!(false);
            name(row, of_it, (None, None));
            continue;
        }
        let Some(at) = at else { continue };
        let (was, since) = (&looks[..at], &looks[at + 1..]);
        let since: Vec<&Value> = since.iter().copied().chain([&*row]).collect();
        let has = since.iter().filter(|r| of(r, &figure).is_some()).count();
        if has < AFTER && since.len() < LONGEST {
            continue;
        }
        let was = was.iter().rev().filter(|r| of(r, &figure).is_some());
        let was = mean(was.take(BEFORE).copied(), &figure);
        let is = mean(since.into_iter(), &figure).filter(|_| has >= AFTER);
        let fell = was.zip(is).is_some_and(|(was, is)| is < was * FALLEN);
        row["judged"][&task] = json!(fell);
        if !fell {
            name(row, of_it, (was, is));
        }
    }
    Ok(())
}

// What the look `row` says of `task`, "" where it does not name it.
#[must_use]
pub fn said(row: &Value, task: &str) -> String {
    let of = &row["mends"][task];
    let Some(figure) = of["figure"].as_str() else {
        return String::new();
    };
    let unit = if figure == turns::NAME {
        "an hour"
    } else if promotion::over(figure).is_some() {
        "a change"
    } else if figure == slower::NAME || figure == refused::NAME {
        "a look"
    } else {
        "a task"
    };
    if of["after"].is_null() {
        return format!("{task} was to lower {figure} and is closed, and no look can say whether it fell: the figure is no more in {LIMITS}, or a week of looks went by without it");
    }
    let value = |k: &str| {
        let v = of[k].as_f64();
        v.map_or_else(|| "none".to_owned(), |v| format!("{v:.1}"))
    };
    format!(
        "{task} was to lower {figure} and is closed, and the figure has not fallen: {} {unit} up to its landing, {} over the {AFTER} looks after",
        value("before"),
        value("after")
    )
}
