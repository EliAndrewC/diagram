// EACH FEATURE HELD TO THE PRICE THE GM WAS TOLD, by the runner. A price is a line of the feature's `plan.md`, as staging holds it:
// `**Price**: 3 to 5 points, told 2026-12-29T01:00Z`. The spend is counted from the first such line's time and held to the last line's
// points, so a raise is a second line under the first, for the whole and not for the rest.
//
// WHAT IS THE FEATURE'S: its own tasks, those of the successors its spec names, and every task the record says came of one of them
// (`karo_lane::pool_hold::came_of`); a repair is, where a task it mended is. THE SHARE DONE is of all of those known now: the ones finished
// since the price was told, beside the ones whose boxes are open.
//
// Every [`EVERY_S`] each is looked at ([`Row::standing`]). ON COURSE to pass its price, the session is told once a price ([`TOLD`]). At
// [`STOP_AT`] times it, the feature, its successors and what came of them are held ([`STOPPED`]) with the word `price`, which holds no task already
// with a builder; a task filed later is held at the next look, and one the session let go is not held again. The hold stands until a new price
// does ([`LIFTED`]), though the reckoned points fall: they are a share, and other work handed in makes it smaller. A spend that cannot be read
// moves nothing. A feature whose tasks are with builders and that has NO PRICE is said once ([`BARE`]).
// PROCESS: WORK_PRICED_BEFORE_START.told_on_course, WORK_PRICED_BEFORE_START.stop_past_price, WORK_PRICED_BEFORE_START.new_price_is_told
// PROCESS: WORK_PRICED_BEFORE_START.price_told_first, WORK_PRICED_BEFORE_START.spend_beside_share

use std::collections::BTreeSet;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use karo_gate_core::Reply;
use karo_gate_measure_usage::measure::usage_log::list_prices::aside;
use karo_gate_measure_usage::measure::usage_log::report::spend::{since, Spend};
use karo_lane::pool_hold::{self, came_of, on};
use karo_queue::builder_queue::{policy, spec_texts};
use karo_records::features::lookup::{features, At as Where, Which};
use karo_records::features::successors;
use karo_text::names::{key_of, lane_dir, STANDALONE};
use serde_json::{json, Value};

use super::restart::{is, At};
use super::WHY;
use crate::log;

pub const TOLD: &str = "price-told";
pub const STOPPED: &str = "price-stopped";
pub const LIFTED: &str = "price-lifted";
pub const BARE: &str = "price-wanted";
// The seconds between two looks.
// PROCESS: GUESS (a point of the week took over half an hour at the most tokens an hour yet logged)
const EVERY_S: f64 = 900.0;
// How many times its price a feature may spend before no more of it is handed out.
// PROCESS: WORK_PRICED_BEFORE_START.stop_past_price
const STOP_AT: f64 = 1.5;
// Under how many points spent, or tasks done, no course is read from them: the week is read in whole points.
// PROCESS: GUESS
const FEW: f64 = 2.0;
// The file whose text is the time of the last look, in the lane's directory.
const LOOKED: &str = "price-looked";
// How a price's line opens.
const LINE: &str = "**Price**:";

// A feature's price as its plan holds it.
#[derive(Debug, Clone, PartialEq)]
struct Price {
    // The last line's points, the upper end of a range.
    points: f64,
    // When the first line was told, epoch seconds.
    told: f64,
    // The last line's words, which a new price's differ from.
    words: String,
}

// The points and the time of one price's line, less its opening.
fn one(line: &str) -> Option<(f64, f64)> {
    let (points, told) = line.split_once("point")?;
    let points = points
        .split(|c: char| !c.is_ascii_digit() && c != '.')
        .filter_map(|n| n.parse::<f64>().ok())
        .last()?;
    let told = told.split_once("told ")?.1.split_whitespace().next()?;
    let told = told.trim_end_matches([',', '.', ';', ')']);
    let told = if told.contains('T') {
        told.to_owned()
    } else {
        // a day alone counts from its start
        format!("{told}T00:00:00Z")
    };
    Some((points, karo_os::iso::parse(&told)?))
}

// The price the plan `text` holds; none where it holds none that can be read.
fn price(text: &str) -> Option<Price> {
    let mut out: Option<Price> = None;
    for words in text.lines().filter_map(|l| l.strip_prefix(LINE)) {
        let Some((points, told)) = one(words) else {
            continue;
        };
        out = Some(Price {
            points,
            told: out.map_or(told, |p| p.told),
            words: words.trim().to_owned(),
        });
    }
    out
}

// Where a feature stands beside its price.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Standing {
    Within,
    // It heads past its price, or is past it.
    Course,
    // It spent [`STOP_AT`] times its price.
    Stop,
}

// A priced feature that is open, or has tasks open in what came of it.
struct Row {
    key: String,
    price: Price,
    // None where the week was not read since.
    spend: Option<Spend>,
    // Its open tasks, and those of them that are of no feature of its own.
    open: usize,
    came: Vec<String>,
    // It and its successors.
    keys: BTreeSet<String>,
}

#[expect(clippy::cast_precision_loss, reason = "a count of tasks")]
fn count(n: usize) -> f64 {
    n as f64
}

impl Row {
    // The share of its known tasks finished.
    fn done(&self, s: &Spend) -> f64 {
        let done = count(s.finished.len());
        done / (done + count(self.open)).max(1.0)
    }

    // The points it will come to where what is left costs what the done part did; none while too little is done to tell.
    fn heading(&self, s: &Spend) -> Option<f64> {
        let told = s.points >= FEW && count(s.finished.len()) >= FEW;
        told.then(|| s.points / self.done(s))
    }

    fn standing(&self) -> Standing {
        let Some(s) = &self.spend else {
            return Standing::Within;
        };
        let most = self.price.points;
        if s.points >= STOP_AT * most {
            Standing::Stop
        } else if s.points > most || self.heading(s).is_some_and(|h| h > most) {
            Standing::Course
        } else {
            Standing::Within
        }
    }

    // Its figures in words.
    fn figures(&self) -> String {
        let Some(s) = &self.spend else {
            return format!(
                "price {}; the week was not read since, so its spend is unknown",
                self.price.words
            );
        };
        let heading = self.heading(s).map_or_else(
            || "too little is done to say where it heads".to_owned(),
            |h| format!("heading for {h:.0}"),
        );
        format!(
            "{:.1} points spent (the price: {}), {} of its {} known tasks done ({:.0}%), {heading}{}",
            s.points,
            self.price.words,
            s.finished.len(),
            s.finished.len() + self.open,
            100.0 * self.done(s),
            aside(&s.unlisted)
        )
    }
}

// What one look finds.
struct Look {
    rows: Vec<Row>,
    // The open features with no price that can be read.
    bare: Vec<String>,
}

// The features of `keys` and their successors, by the specs under `clone`.
fn with_successors(clone: &Path, all: &[(String, PathBuf)], key: &str) -> BTreeSet<String> {
    let mut keys = BTreeSet::new();
    let mut todo = vec![key.to_owned()];
    while let Some(k) = todo.pop() {
        let dir = all
            .iter()
            .find(|(n, _)| *n == k)
            .map(|(_, d)| clone.join(d));
        if keys.insert(k) {
            let spec = spec_texts(&dir.into_iter().collect::<Vec<_>>(), "spec.md");
            todo.extend(spec.iter().flat_map(|t| successors(t)));
        }
    }
    keys
}

// The priced features, but the closed ones with nothing left open, at `now` (epoch seconds), and the open ones with no price; none where no plan could be read.
fn look(common: &Path, now: f64) -> Option<Look> {
    let clone = crate::git::pool_tree(common);
    let listed = features(Where::Tree(&clone), Which::All).ok()?;
    let open = features(Where::Tree(&clone), Which::Open).ok()?;
    let all: Vec<(String, PathBuf)> = listed
        .iter()
        .map(|f| (key_of(&f.name), clone.join(&f.path)))
        .collect();
    let dirs: Vec<PathBuf> = all.iter().map(|(_, d)| d.clone()).collect();
    let plans = spec_texts(&dirs, "plan.md");
    if plans.iter().all(String::is_empty) {
        return None;
    }
    // the boxes below are read once for all the features
    let _one = policy::sweep::Sweep::begin();
    let of = came_of::read(common);
    let boxes = |key: &str| policy::run::feature(&clone, key).unwrap_or_default();
    let mut rows = Vec::new();
    for ((key, _), plan) in all.iter().zip(&plans) {
        let Some(price) = price(plan) else {
            continue;
        };
        let keys = with_successors(&clone, &all, key);
        let others = came_of::of_features(&of, &keys);
        let own: usize = keys.iter().map(|k| boxes(k).len()).sum();
        let homes: BTreeSet<&str> = others
            .iter()
            .filter_map(|n| Some(n.split_once(' ')?.0))
            .collect();
        let came: Vec<String> = homes
            .into_iter()
            .flat_map(|k| boxes(k).into_iter().map(move |(id, _)| format!("{k} {id}")))
            .filter(|n| others.contains(n))
            .collect();
        let left = own + came.len();
        // an open feature with every box ticked keeps its stop: a task may be filed to it yet
        if left == 0 && !open.iter().any(|f| key_of(&f.name) == *key) {
            continue;
        }
        let inside = |n: &str| {
            others.contains(n) || n.split_once(' ').is_some_and(|(k, _)| keys.contains(k))
        };
        rows.push(Row {
            key: key.clone(),
            spend: since(common, (price.told, now), &inside),
            price,
            open: left,
            came,
            keys,
        });
    }
    let bare = open
        .iter()
        .map(|f| key_of(&f.name))
        .filter(|k| k != STANDALONE && !rows.iter().any(|r| r.key == *k))
        .collect();
    Some(Look { rows, bare })
}

// How the reason of the stop of the feature `key` opens, by which the hold is known for this file's own.
fn mark(key: &str) -> String {
    format!("feature {key} is past its price: ")
}

// The sweep at `at`, where [`EVERY_S`] have passed since the last: what is owed the session and the holds set and taken off. The lines
// written.
#[must_use]
pub fn sweep(at: At<'_>) -> Vec<Value> {
    let clock = karo_os::iso::parse(at.now).unwrap_or(0.0);
    let file = lane_dir(at.common).join(LOOKED);
    let last = std::fs::read_to_string(&file).unwrap_or_default();
    let last = karo_os::iso::parse(last.trim()).unwrap_or(0.0);
    if clock - last < EVERY_S {
        return Vec::new();
    }
    let _ = std::fs::create_dir_all(lane_dir(at.common));
    let _ = karo_os::file_swap::put(&file, at.now.as_bytes());
    look(at.common, clock).map_or_else(Vec::new, |l| {
        let mut made = held_to(at, &l.rows);
        made.extend(wanted(at, &l.bare));
        made
    })
}

// The moves of the lane's `lines` that told the session of the row `r` at its price.
fn said_of<'a>(lines: &'a [Value], r: &Row) -> Vec<&'a Value> {
    let ours = |l: &&Value| {
        (is(l, TOLD) || is(l, STOPPED))
            && l["feature"] == r.key.as_str()
            && l["price"] == r.price.words.as_str()
    };
    lines.iter().filter(ours).collect()
}

// Whether the row `r` passed its price with nobody told before it did.
fn missed(lines: &[Value], r: &Row) -> bool {
    let most = r.price.points;
    let within = |l: &&Value| l["points"].as_f64().is_some_and(|p| p <= most);
    r.spend.as_ref().is_some_and(|s| s.points > most)
        && !said_of(lines, r).first().is_some_and(within)
}

// Whether the row `r` was stopped at its price, which stands until another does.
fn stopped(lines: &[Value], r: &Row) -> bool {
    said_of(lines, r).iter().any(|l| is(l, STOPPED))
}

// Each feature of `bare`, those with no price, that a builder holds a tree for, said to the session once.
fn wanted(at: At<'_>, bare: &[String]) -> Vec<Value> {
    let lines = log::read(at.common);
    let trees = karo_text::builder_pool::read(at.common);
    let worked = |k: &String| trees.iter().any(|t| !t.free() && key_of(&t.feature) == *k);
    let told = |k: &String| {
        lines
            .iter()
            .any(|l| is(l, BARE) && l["feature"] == k.as_str())
    };
    let mut made = Vec::new();
    for k in bare.iter().filter(|k| worked(k) && !told(k)) {
        let line = format!("lane: feature {k} is being worked with no price told: tell the GM what is left of it will take, in points of the week, and write `{LINE} <points> points, told <UTC time>` in its plan.md, on staging; until then nothing holds its spend");
        let owed = json!({"why": WHY, "line": line});
        made.extend(super::said(
            at.common,
            at.now,
            &owed,
            &json!({"move": BARE, "feature": k}),
        ));
    }
    made
}

// What the look's `rows` ask for.
fn held_to(at: At<'_>, rows: &[Row]) -> Vec<Value> {
    let lines = log::read(at.common);
    let mut held = pool_hold::recorded(at.common);
    let mut made = Vec::new();
    // a stop whose feature has another price, or is closed or priced no more
    let stands = |reason: &str| {
        let own = rows.iter().find(|r| reason.starts_with(&mark(&r.key)));
        own.is_some_and(|r| stopped(&lines, r))
    };
    let over = held
        .iter()
        .filter(|h| h.on == [on::PRICE] && !stands(&h.reason));
    let over: Vec<String> = over.map(|h| h.name.clone()).collect();
    if !over.is_empty() {
        let gone = pool_hold::clear(at.common, &over);
        held.retain(|h| !gone.contains(&h.name));
        let line = format!(
            "lane: {} are handed out again, their feature with a new price, or closed",
            gone.join(", ")
        );
        let owed = json!({"why": WHY, "line": line, super::INFO: true});
        made.extend(super::said(
            at.common,
            at.now,
            &owed,
            &json!({"move": LIFTED, "tasks": gone}),
        ));
    }
    for r in rows {
        let before = said_of(&lines, r);
        let points = r.spend.as_ref().map_or(0.0, |s| s.points);
        let mv = |m: &str, tasks: &[String]| json!({"move": m, "feature": r.key, "price": r.price.words, "points": points, "tasks": tasks});
        let standing = if stopped(&lines, r) {
            Standing::Stop
        } else {
            r.standing()
        };
        match standing {
            Standing::Within => {}
            Standing::Course if !before.is_empty() => {}
            Standing::Course => {
                let line = format!(
                    "lane: feature {} is on course to pass its price: {}. Tell the GM in your next message, with why; work on it goes on until {STOP_AT} times the price (make work-price)",
                    r.key, r.figures()
                );
                let owed = json!({"why": WHY, "line": line});
                made.extend(super::said(at.common, at.now, &owed, &mv(TOLD, &[])));
            }
            Standing::Stop => {
                let once = |n: &String| {
                    let had = |l: &&Value| {
                        l["tasks"]
                            .as_array()
                            .is_some_and(|t| t.iter().any(|x| x == n.as_str()))
                    };
                    !before.iter().any(had) && !held.iter().any(|h| h.name == *n)
                };
                let mut names: Vec<String> = r.keys.iter().cloned().collect();
                names.extend(r.came.iter().cloned());
                names.retain(once);
                let reason = mark(&r.key) + &r.figures();
                let on = [on::PRICE.to_owned()];
                if names.is_empty()
                    || pool_hold::set_as(at.common, &names, (&reason, at.now), (None, &on)).is_err()
                {
                    continue;
                }
                let line = format!(
                    "lane: {reason}. No more of it is handed out (held: {}); what is with a builder is finished. Tell the GM now, with why. Once they have spoken, write the new price for the whole under the old in its plan.md (`{LINE} <points> points, told <UTC time>`), on staging, and the runner lifts the hold; or make pool-hold CLEAR=1 TASKS=\"{}\"",
                    names.join(", "),
                    names.join(" ")
                );
                let mut owed = json!({"why": WHY, "line": line});
                // a task filed since joins the stop the session knows of
                if before.iter().any(|l| is(l, STOPPED)) {
                    owed[super::INFO] = true.into();
                }
                made.extend(super::said(at.common, at.now, &owed, &mv(STOPPED, &names)));
            }
        }
    }
    made
}

// `make work-price` in the clone whose git common directory is `common`, at `now`: each priced feature's figures, and the open features with no price; last `NUMBER <those that passed their price with nobody told before> WORK <those priced>`.
#[must_use]
pub fn cli(common: &Path, now: &str) -> Reply {
    let clock = karo_os::iso::parse(now).unwrap_or(0.0);
    let Some(found) = look(common, clock) else {
        return Reply {
            stdout: String::new(),
            stderr: "work-price: no feature's plan.md could be read\n".to_owned(),
            code: 1,
        };
    };
    let lines = log::read(common);
    let mut out = String::new();
    for r in &found.rows {
        let what = match r.standing() {
            _ if stopped(&lines, r) => "STOPPED until a new price stands",
            Standing::Within => "within its price",
            Standing::Course => "ON COURSE TO PASS IT, or past it",
            Standing::Stop => "PAST THE STOP, held at the runner's next look",
        };
        let _ = writeln!(out, "feature {}: {what} - {}", r.key, r.figures());
    }
    if found.rows.is_empty() {
        out.push_str("No feature that is open, or has tasks open, has a price in its plan.md.\n");
    }
    if !found.bare.is_empty() {
        let _ = writeln!(out, "Open with no price: {}.", found.bare.join(", "));
    }
    out.push_str("A feature's points are the week's rise by its share of the finished tasks' tokens. What came of it is counted where a builder of it filed it, or OF= named its parent.\n");
    let untold = found.rows.iter().filter(|r| missed(&lines, r)).count();
    let _ = writeln!(out, "NUMBER {untold} WORK {}", found.rows.len());
    Reply {
        stdout: out,
        stderr: String::new(),
        code: 0,
    }
}

#[cfg(test)]
mod tests;
