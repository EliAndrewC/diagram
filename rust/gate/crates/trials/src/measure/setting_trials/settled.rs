// `make settled`: the answers trials and measurements gave, each with the figures it held under, and whether it still stands. An answer is
// SETTLED while every figure it rests on is near what it was, and OWED AGAIN once one has moved further than it may; a question nobody has
// answered is NEVER TRIED.
//
// - The answers kept by hand are `.settings/results.json`; those of the trials looked at by themselves are read from the trials' log, where
//   the look writes the figures ([`rests_on`]).
// - `moved`, run behind the four-hourly look at finished tasks: an answer that is owed again is told to the session, once.
// PROCESS: SETTING_CHANGED_WITHOUT_TASK.result_stands_while_near

use std::collections::BTreeMap;
use std::fmt::Write as _;

use serde::Deserialize;
use serde_json::{json, Value};

use super::conditions::{self, Figures};
use super::record::{self, append, text};
use super::Place;
use crate::measure::how_sure::known::Period;
use crate::measure::how_sure::stamp;

pub const FILE: &str = ".settings/results.json";
// The hours before now that an answer's figures are read over: a day holds the busy hours and the quiet ones. GUESS.
// PROCESS: GUESS
const HOURS: f64 = 24.0;

// How far a figure may move: a share (`40%`: to 1.4 times what it was, or to 1.4 times less), or that much in its own unit (`5`). A share goes
// by times both ways, since a fall of 100% could never be passed.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Far {
    Share(f64),
    Much(f64),
}

impl Far {
    fn of(word: &str) -> Result<Self, String> {
        let number = word.trim_end_matches('%').parse().ok();
        let n = number.filter(|n: &f64| *n > 0.0);
        let n =
            n.ok_or_else(|| format!("may move \"{word}\": a number above 0, or a share as 40%"))?;
        Ok(if word.ends_with('%') {
            Self::Share(n / 100.0)
        } else {
            Self::Much(n)
        })
    }

    fn passed(self, then: f64, now: f64) -> bool {
        match self {
            Self::Share(s) => now > then * (1.0 + s) || now < then / (1.0 + s),
            Self::Much(m) => (now - then).abs() > m,
        }
    }
}

// One answer, as the file holds it.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct Answer {
    id: String,
    asks: String,
    answer: String,
    taken: String,
    source: String,
    // What is done now because of it, and what would be done if it came out otherwise.
    decides: String,
    // The setting it is about, with the values tried; none for an answer about no setting.
    #[serde(default)]
    setting: String,
    #[serde(default)]
    tried: Vec<f64>,
    // Each figure with its value then; none where no record holds it.
    rests_on: BTreeMap<String, Option<f64>>,
    // How far a figure may move for this answer, where that is not the file's own.
    #[serde(default)]
    may_move: BTreeMap<String, String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Kept {
    // How far each figure may move; `a setting` stands for every one that is a setting.
    may_move: BTreeMap<String, String>,
    results: Vec<Answer>,
}

// The answer of a trial that was looked at by itself; none for one not judged, or looked at before the figures were kept.
fn looked(line: &Value) -> Option<Answer> {
    let rests_on: BTreeMap<String, Option<f64>> =
        serde_json::from_value(line["rests_on"].clone()).ok()?;
    let word = text(line, "word");
    if word == "NOT JUDGED" || rests_on.is_empty() {
        return None;
    }
    let tried = ["from", "to"].map(|k| text(line, k).parse().ok());
    Some(Answer {
        id: text(line, "trial").to_owned(),
        asks: format!(
            "is {} better at {} than at {}?",
            text(line, "setting"),
            text(line, "to"),
            text(line, "from")
        ),
        answer: word.to_owned(),
        taken: text(line, "set").to_owned(),
        source: karo_text::logs_dir::SETTING_TRIALS.to_owned(),
        decides: "the value that stands; CANNOT TELL keeps the higher of a limit".to_owned(),
        setting: text(line, "setting").to_owned(),
        tried: tried.into_iter().flatten().collect(),
        rests_on,
        may_move: BTreeMap::new(),
    })
}

// The answers kept, by hand and by the look, with how far each figure may move. Of two looks at the same pair of values the newer stands.
fn answers(place: &Place) -> Result<Kept, String> {
    let at = place.tree.join(FILE);
    let read = std::fs::read_to_string(at).map_err(|e| format!("{FILE}: {e}"))?;
    let mut kept: Kept = serde_json::from_str(&read).map_err(|e| format!("{FILE}: {e}"))?;
    for line in record::lines(&record::kept(&place.tree)) {
        let Some(new) = looked(&line) else {
            continue;
        };
        let pair = |a: &Answer| (a.setting.clone(), a.asks.clone());
        kept.results.retain(|a| pair(a) != pair(&new));
        kept.results.push(new);
    }
    Ok(kept)
}

// An answer beside the figures of now.
struct Stand {
    moved: Vec<String>,
    near: Vec<String>,
    // The figures that cannot be compared: not on record then, or not now.
    unread: Vec<String>,
}

impl Kept {
    fn far(&self, a: &Answer, figure: &str) -> Result<Far, String> {
        let own = a.may_move.get(figure).or_else(|| self.may_move.get(figure));
        let word = own.or_else(|| self.may_move.get("a setting"));
        Far::of(word.map_or("", String::as_str))
            .map_err(|e| format!("{FILE}: {}, {figure}: {e}", a.id))
    }

    fn stand(&self, place: &Place, now: &Figures, a: &Answer) -> Result<Stand, String> {
        let mut s = Stand {
            moved: Vec::new(),
            near: Vec::new(),
            unread: Vec::new(),
        };
        for (figure, then) in &a.rests_on {
            let far = self.far(a, figure)?;
            let Some(then) = *then else {
                s.unread.push(format!("{figure}, not on record then"));
                continue;
            };
            let Some(now) = conditions::now(&place.tree, now, figure) else {
                s.unread.push(format!("{figure}, not on record now"));
                continue;
            };
            let words = format!("{}, now {now}", conditions::said(figure, then));
            if far.passed(then, now) {
                s.moved.push(words);
            } else {
                s.near.push(words);
            }
        }
        Ok(s)
    }
}

// Whether `a` answers for `setting` at `to`: a value within those tried.
fn covers(a: &Answer, setting: &str, to: Option<f64>) -> bool {
    let (least, most) = a
        .tried
        .iter()
        .fold((f64::INFINITY, f64::NEG_INFINITY), |(l, m), v| {
            (l.min(*v), m.max(*v))
        });
    (setting.is_empty() || a.setting == setting) && to.is_none_or(|t| least <= t && t <= most)
}

fn holds(a: &Answer, ask: &str) -> bool {
    let all = format!("{} {} {}", a.id, a.asks, a.answer).to_lowercase();
    ask.to_lowercase()
        .split_whitespace()
        .all(|w| all.contains(w))
}

fn one(a: &Answer, s: &Stand) -> String {
    let word = if s.moved.is_empty() {
        "SETTLED"
    } else {
        "OWED AGAIN"
    };
    let mut out = format!(
        "- {word}: {} (`{}`, taken {})\n  - answer: {}\n",
        a.asks, a.id, a.taken, a.answer
    );
    for (what, list) in [
        ("moved too far", &s.moved),
        ("near", &s.near),
        ("not compared", &s.unread),
    ] {
        if !list.is_empty() {
            let _ = writeln!(out, "  - {what}: {}", list.join("; "));
        }
    }
    let _ = writeln!(out, "  - decides: {}\n  - from: {}", a.decides, a.source);
    out
}

const fn day_before(now: f64) -> Period {
    (now - HOURS * 3600.0, now)
}

// The figures an answer's trial held under over `over`, as its line keeps them: those measured, and the other settings with a sheet.
pub fn rests_on(place: &Place, set: &Value, over: Period) -> Value {
    let mut all = conditions::measured(&place.common, over);
    for (name, value) in set["others"].as_object().into_iter().flatten() {
        if let Some(v) = value.as_str().and_then(|v| v.parse().ok()) {
            all.insert(name.clone(), v);
        }
    }
    json!(all)
}

// The answers kept for `setting` at `to` that hold the words of `ask`, each where it stands; `to` a number, or empty.
pub fn list(place: &Place, setting: &str, to: &str, ask: &str, now: f64) -> Result<String, String> {
    let value = to.parse().ok();
    if !to.is_empty() && (value.is_none() || setting.is_empty()) {
        return Err("TO= takes a number, beside SET=".to_owned());
    }
    let kept = answers(place)?;
    let figures = conditions::measured(&place.common, day_before(now));
    let (mut out, mut owed, mut found) = (String::new(), 0, 0);
    for a in kept
        .results
        .iter()
        .filter(|a| covers(a, setting, value) && holds(a, ask))
    {
        let stand = kept.stand(place, &figures, a)?;
        found += 1;
        owed += usize::from(!stand.moved.is_empty());
        out += &one(a, &stand);
    }
    if found == 0 {
        out += "- NEVER TRIED: no answer is kept for this. Before a trial: would its answer change what we do?\n";
    }
    let told = record::lines(&record::log(&place.common));
    let week = now - 7.0 * 86_400.0;
    let told = told
        .iter()
        .filter(|r| r["event"] == "moved" && record::at(r) >= week);
    Ok(format!(
        "# What trials have settled (make settled)\n\n{out}\nKEPT {found} OWED {owed} TOLD {} in the last week.\nSETTLED needs no new trial. OWED AGAIN is not relied on, and is tried again only where another answer would change what we do.\n",
        told.count()
    ))
}

// Each answer owed again that the session has not been told of, told together by one line of the trials' log, which the runner hands on.
pub fn moved(place: &Place, now: f64) -> Result<String, String> {
    let log = record::log(&place.common);
    let rows = record::lines(&log);
    let kept = answers(place)?;
    let figures = conditions::measured(&place.common, day_before(now));
    let (mut names, mut told) = (Vec::new(), Vec::new());
    for a in &kept.results {
        // an answer taken again has a new date, and may be told of again
        let name = format!("{}@{}", a.id, a.taken);
        let before = |r: &Value| {
            r["event"] == "moved"
                && r["answers"]
                    .as_array()
                    .is_some_and(|n| n.contains(&json!(name)))
        };
        let stand = kept.stand(place, &figures, a)?;
        if stand.moved.is_empty() || rows.iter().any(before) {
            continue;
        }
        told.push(format!(
            "\"{}\" ({}; moved: {})",
            a.asks,
            a.answer,
            stand.moved.join("; ")
        ));
        names.push(name);
    }
    if names.is_empty() {
        return Ok("no answer has moved that was not told\n".to_owned());
    }
    let tell = format!(
        "answers of earlier trials no longer hold, for the machine has changed: {}. Do not rely on them; try one again only where another answer would change what we do. All of it: make settled",
        told.join(", ")
    );
    let utc = stamp(now);
    append(
        &log,
        &json!({"event": "moved", "trial": format!("answers@{utc}"), "utc": utc, "answers": names, "tell": tell}),
    )?;
    Ok(format!("{tell}\n"))
}
