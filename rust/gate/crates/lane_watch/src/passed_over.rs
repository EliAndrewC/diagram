// PROCESS: GM_ESCALATIONS_FILTERED.complaint_proved
// The tasks started while a weightier one stood free in the queue (`make passed-over`, S2455): the number of the GM's complaint of
// 2026-12-28, that they ask whether a thing is done and hear that it sat far back in the queue though it mattered more than what was built.
//
// A start is a task's first brief in the pool's log. It is bad where, at that moment, a weightier task ([`worth`]) was filed, open, never
// started and free to start ([`free`]), and it is laid to the weightiest such task alone. The queue is read as it stood ([`past`]), but a
// task's worth is what is known of it now, held of it from its filing on: a worth found out later was there to be found.
//
// An owed repair that waits is not among the tasks passed over: it is a row of the lane's log and no task of the queue's.
//
// The last line is what a complaint's number is read by (the escalation guard's `complaint.rs`): `NUMBER <a figure> WORK <a count>`. It is
// a share of the starts, so that building less does not better it.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::Path;

use karo_gate_core::scatter;
use karo_gate_core::Reply;
use karo_lane::pool_hold;
use karo_os::iso;
use karo_queue::builder_queue::policy::held::Crates;

use crate::watchdog::reply;
use free::{Ground, Kept, Moment};
use past::{Asks, Past, STAGING};
use starts::Starts;
use worth::{Known, Weight};

mod free;
mod past;
mod starts;
mod worth;

// A stretch of time, as asked and in epoch seconds.
struct Stretch<'a> {
    since: &'a str,
    until: &'a str,
    from: f64,
    to: f64,
}

// The stretch from `since` to `until`, `now` where that is empty; why not where they are none.
fn stretch<'a>((since, until): (&'a str, &'a str), now: &'a str) -> Result<Stretch<'a>, String> {
    let until = if until.is_empty() { now } else { until };
    match (iso::parse(since), iso::parse(until)) {
        (Some(from), Some(to)) if from < to => Ok(Stretch {
            since,
            until,
            from,
            to,
        }),
        _ => Err(format!(
            "SINCE=\"{since}\" UNTIL=\"{until}\" is no stretch of time, as 2026-12-28T04:58:37Z"
        )),
    }
}

// A waiting task that starts went before.
#[derive(Default)]
struct Passed {
    // the starts before which it stood free, and those of them laid to it as the weightiest
    before: usize,
    laid: usize,
    // whether the session held it at one of them
    held: bool,
    weight: Option<Weight>,
}

// What the starts of a stretch came to.
#[derive(Default)]
struct Count {
    started: usize,
    bad: usize,
    // those of the bad starts that were themselves a bug whose harm nothing tells, or a measurement
    bad_bugs: usize,
    bad_measures: usize,
    passed: BTreeMap<String, Passed>,
    // the weightier tasks that could not start, by what kept them, each with at how many starts
    kept: BTreeMap<(String, Kept), usize>,
}

// What is known now of each task ever open in `past`'s stretch, from its line there, its line in its own file today and the refused steps
// that name it.
fn known(
    asks: &dyn Asks,
    past: &Past,
    moved: &BTreeMap<String, String>,
) -> BTreeMap<String, Known> {
    let steps = format!("{STAGING}:rust/gate/crates/checks/builder-steps.json");
    let rows = worth::rows(&asks.git(&["show", &steps]).unwrap_or_default());
    // each task's id as a file is named by it
    let file = |name: &str| {
        let (key, id) = name.split_once(' ').unwrap_or_default();
        if key == karo_text::names::STANDALONE {
            id.to_owned()
        } else {
            format!("F{key}.{id}")
        }
    };
    let ids: Vec<(&String, String)> = past
        .lines
        .keys()
        .map(|n| (n, file(moved.get(n).unwrap_or(n))))
        .collect();
    let dirs = ["open", "closed"].map(|d| format!("{STAGING}:specs/{d}/standalone-tasks"));
    let names: String = ids
        .iter()
        .flat_map(|(_, id)| dirs.iter().map(move |d| format!("{d}/{id}.md\n")))
        .collect();
    let read = past::blobs(
        &asks.batch(names).unwrap_or_default(),
        ids.len() * dirs.len(),
    );
    ids.iter()
        .zip(read.chunks(dirs.len()))
        .map(|((name, id), texts)| {
            let mut k = Known::default();
            k.read(&past.lines[*name]);
            for text in texts.iter().flatten() {
                k.read(&past::line_of(id, text).unwrap_or_default());
                k.measures |= past::measures(id, text);
            }
            if let Some(n) = rows.get(id) {
                k.step(*n);
            }
            ((*name).clone(), k)
        })
        .collect()
}

// The starts of `s` judged one by one, `past` moved on to each.
fn count(
    s: &Stretch,
    mut past: Past,
    starts: &Starts,
    known: &BTreeMap<String, Known>,
    ground: &Ground,
) -> Count {
    let mut out = Count::default();
    let within = |at: f64| (s.from..s.to).contains(&at);
    for start in starts.all.iter().filter(|b| within(b.at)) {
        past.go_to(start.at);
        let open = past.open();
        let lines = start.held.iter().filter_map(|t| past.lines.get(t));
        let held = ground.paths(lines);
        let m = Moment {
            at: start.at,
            open: &open,
            held: &held,
        };
        let weight = |name: &str| known.get(name).map_or(Weight::Untold, |k| k.at(start.at));
        let mut waiting: Vec<(Weight, &str)> = open
            .iter()
            .filter(|n| starts.first.get(**n).is_none_or(|first| *first > start.at))
            .map(|n| (weight(n), *n))
            .filter(|(w, _)| w.outweighs(Weight::Untold))
            .collect();
        // the weightiest first, and of two alike the one filed first
        let filed = |n: &str| past.filed.get(n).copied().unwrap_or_default();
        waiting.sort_by(|a, b| {
            let by_weight = b.0.partial_cmp(&a.0).unwrap_or(std::cmp::Ordering::Equal);
            by_weight.then(filed(a.1).total_cmp(&filed(b.1)))
        });
        let why: Vec<Option<Kept>> = waiting
            .iter()
            .map(|(w, n)| ground.kept(n, &past.lines, &m, w.is_urgent()))
            .collect();
        for task in &start.tasks {
            out.started += 1;
            if starts::is_repair(task) {
                continue;
            }
            let own = weight(task);
            let mut laid = false;
            for ((w, n), why) in waiting.iter().zip(&why) {
                if !w.outweighs(own) {
                    continue;
                }
                if let Some(why) = why {
                    *out.kept.entry(((*n).to_owned(), *why)).or_default() += 1;
                    continue;
                }
                let p = out.passed.entry((*n).to_owned()).or_default();
                p.before += 1;
                p.laid += usize::from(!laid);
                p.held |= ground.session_holds(n, start.at);
                p.weight = Some(*w);
                laid = true;
            }
            if laid {
                let own = known.get(task);
                out.bad += 1;
                out.bad_bugs += usize::from(own.is_some_and(|k| k.harm_untold(start.at)));
                out.bad_measures += usize::from(own.is_some_and(|k| k.measures));
            }
        }
    }
    out
}

// When each of `names` was filed, epoch seconds: seen in the stretch, else the commit that added its own file. None for a task that stood
// in a feature's list before the stretch began.
fn filed(asks: &dyn Asks, past: &Past, names: &[&String]) -> BTreeMap<String, f64> {
    let mut out: BTreeMap<String, f64> = BTreeMap::new();
    let mut of: BTreeMap<&str, &str> = BTreeMap::new();
    for name in names {
        if let Some(at) = past.filed.get(*name) {
            out.insert((*name).clone(), *at);
        } else if let Some(path) = past.paths.get(*name).filter(|p| !p.ends_with("/tasks.md")) {
            of.insert(path, name);
        }
    }
    if of.is_empty() {
        return out;
    }
    let mut args = vec![
        "log",
        "--first-parent",
        "-m",
        "--no-renames",
        "--diff-filter=A",
        "--name-only",
        "--format=C %ct",
        STAGING,
        "--",
    ];
    args.extend(of.keys());
    let mut at = 0.0;
    for line in asks.git(&args).unwrap_or_default().lines() {
        if let Some(secs) = line.strip_prefix("C ") {
            at = secs.parse().unwrap_or(at);
        } else if let Some(name) = of.get(line) {
            // the newest commit is said first, so the last to name it is the filing
            out.insert((*name).to_owned(), at);
        }
    }
    out
}

#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "whole epoch seconds"
)]
fn utc(at: f64) -> String {
    iso::utc(at as u64)
}

// The lines of the tasks passed over, those most starts are laid to first.
fn passed_lines(
    s: &Stretch,
    c: &Count,
    known: &BTreeMap<String, Known>,
    first: &BTreeMap<String, f64>,
    filed: &BTreeMap<String, f64>,
) -> String {
    let mut out = String::new();
    let mut all: Vec<(&String, &Passed)> = c.passed.iter().collect();
    all.sort_by_key(|(_, p)| std::cmp::Reverse((p.laid, p.before)));
    for (name, p) in all {
        let worth = known[name].said(p.weight.unwrap_or(Weight::Untold));
        let went = first.get(name).filter(|t| **t < s.to);
        let end = went.copied().unwrap_or(s.to);
        let (when, hours) = filed.get(name).map_or_else(
            || {
                let hours = (end - s.from) / 3600.0;
                (
                    format!("filed before {}", s.since),
                    format!("over {hours:.1}"),
                )
            },
            |at| {
                (
                    format!("filed {}", utc(*at)),
                    format!("{:.1}", (end - at) / 3600.0),
                )
            },
        );
        let went = went.map_or_else(
            || format!("not started by {}", s.until),
            |t| format!("started {}", utc(*t)),
        );
        let held = if p.held { ", held by the session" } else { "" };
        let _ = writeln!(
            out,
            "{name}: {worth}; {when}, {went}, {hours} h of waiting{held}; {} starts went before it, {} of them laid to it",
            p.before, p.laid
        );
    }
    out
}

// The whole report: the tasks passed over, those that could not start, the open ones nobody weighed, and the number.
fn report(
    s: &Stretch,
    c: &Count,
    past: &Past,
    known: &BTreeMap<String, Known>,
    lines: &str,
) -> String {
    let mut out = lines.to_owned();
    for ((name, why), n) in &c.kept {
        let _ = writeln!(out, "not counted: {name} at {n} starts, {}", why.said());
    }
    let open = past.open();
    let untold = open
        .iter()
        .filter(|n| known.get(**n).is_none_or(|k| k.at(s.to) == Weight::Untold))
        .count();
    let bugs = open
        .iter()
        .filter(|n| known.get(**n).is_some_and(|k| k.harm_untold(s.to)))
        .count();
    #[expect(clippy::cast_precision_loss, reason = "a few hundred starts")]
    let share = 100.0 * c.bad as f64 / c.started.max(1) as f64;
    let _ = writeln!(
        out,
        "{untold} of the {} tasks open at the end say nothing of their worth, so none of them can count as passed over\n\
         {bugs} of them are bugs with no word of their harm, so one that loses work is not seen as passed over; {} of the bad starts were such a bug\n\
         {} of the bad starts were measurements, which have a class of their own in the queue\n\
         not known of the past: a hold lifted since, whose task counts as free, and an owed repair that waited\n\
         {} of the {} tasks started from {} to {} passed over a weightier one\nNUMBER {share:.1}{}, with its standard error\nNUMBER {share:.1} WORK {}",
        open.len(),
        c.bad_bugs,
        c.bad_measures,
        c.bad,
        c.started,
        s.since,
        s.until,
        scatter::behind(scatter::share(c.bad, c.started)),
        c.started
    );
    out
}

// The clone at a common directory.
struct Clone<'a>(&'a Path);

impl Asks for Clone<'_> {
    fn git(&self, args: &[&str]) -> Option<String> {
        crate::git::git(self.0, args)
    }
    fn batch(&self, names: String) -> Option<Vec<u8>> {
        karo_os::objects::batch(self.0, names)
    }
}

// `make passed-over SINCE=<utc> [UNTIL=<utc>]`, `now` where the second is left out.
#[must_use]
pub fn cli(common: &Path, asked: (&str, &str), now: &str) -> Reply {
    cli_in(common, asked, now, &Clone(common))
}

fn cli_in(common: &Path, asked: (&str, &str), now: &str, asks: &dyn Asks) -> Reply {
    let refused = |why: String| reply(String::new(), format!("passed-over: {why}\n"), 2);
    let s = match stretch(asked, now) {
        Ok(s) => s,
        Err(why) => return refused(why),
    };
    let log = common.join(karo_text::names::POOL_LOG);
    let text = match std::fs::read(&log) {
        Ok(bytes) => String::from_utf8_lossy(&bytes).into_owned(),
        Err(e) => return refused(format!("{} could not be read: {e}", log.display())),
    };
    let Some(past) = Past::read(asks, s.since, s.until) else {
        return refused(format!("staging could not be read from {} on", s.since));
    };
    let map = asks.git(&["show", &format!("{STAGING}:specs/task-map.tsv")]);
    let moved = starts::moves(&map.unwrap_or_default());
    let starts = Starts::read(&text, &moved);
    let ground = Ground {
        holds: pool_hold::read(common),
        crates: Crates::read(&crate::git::pool_tree(common)),
        named: std::cell::RefCell::default(),
    };
    // every task open at any moment of it is weighed before the starts are judged from its beginning
    let mut end = past.clone();
    end.go_to(s.to);
    let known = known(asks, &end, &moved);
    let c = count(&s, past, &starts, &known, &ground);
    let names: Vec<&String> = c.passed.keys().collect();
    let filed = filed(asks, &end, &names);
    let lines = passed_lines(&s, &c, &known, &starts.first, &filed);
    reply(report(&s, &c, &end, &known, &lines), String::new(), 0)
}

#[cfg(test)]
mod tests;
