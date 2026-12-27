// The trials' log, `l7r-lane/trials.jsonl` in the clone's git directory, a line an event: `set`, a setting was set and its trial opened;
// `answer`, what a change of another setting does to a trial; `first`, the kinds put first, said after the set; `look`, the trial closed,
// judged or not. A trial is named by its setting and the time of its set. What the looks showed is kept in the repository too ([`kept`]).

use std::io::Write as _;
use std::path::{Path, PathBuf};

use l7r_text::names::lane_dir;
use l7r_text::{logs_dir, settings_dir};
use serde_json::Value;

use crate::measure::how_sure::known::Period;
use l7r_os::iso::epoch;

use super::sheet::Sheet;

// The hours left out after a set, while the change takes hold. GUESS, the sheets' own.
// PROCESS: GUESS
pub const WARM_H: f64 = 0.5;

// The looks' lines, kept in the repository at `tree`: the tools' log, or the file beside the sheets until it is moved there.
pub fn kept(tree: &Path) -> PathBuf {
    settings_dir::at(tree, logs_dir::SETTING_TRIALS)
}

pub fn log(common: &Path) -> PathBuf {
    lane_dir(common).join("trials.jsonl")
}

// The lines of `file`, one that does not parse passed over.
pub fn lines(file: &Path) -> Vec<Value> {
    std::fs::read_to_string(file)
        .unwrap_or_default()
        .lines()
        .filter_map(|l| serde_json::from_str(l).ok())
        .collect()
}

pub fn append(file: &Path, row: &Value) -> Result<(), String> {
    let write = || {
        std::fs::create_dir_all(file.parent().unwrap_or(file))?;
        let mut f = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(file)?;
        // one write, so that a reader never meets half a line
        f.write_all(format!("{row}\n").as_bytes())
    };
    write().map_err(|e: std::io::Error| format!("{}: {e}", file.display()))
}

pub fn text<'a>(row: &'a Value, key: &str) -> &'a str {
    row[key].as_str().unwrap_or_default()
}

pub fn at(row: &Value) -> f64 {
    epoch(text(row, "utc"))
}

pub fn look_at(row: &Value) -> f64 {
    epoch(text(row, "look_at"))
}

fn is(row: &Value, event: &str) -> bool {
    row["event"] == event
}

// The sets, oldest first.
pub fn sets(rows: &[Value]) -> impl Iterator<Item = &Value> {
    rows.iter().filter(|r| is(r, "set"))
}

// The trials not looked at yet.
pub fn open(rows: &[Value]) -> impl Iterator<Item = &Value> {
    sets(rows).filter(|s| {
        !rows
            .iter()
            .any(|r| is(r, "look") && r["trial"] == s["trial"])
    })
}

// A trial in words: `builders 8 to 12`.
pub fn said(set: &Value) -> String {
    format!(
        "{} {} to {}",
        text(set, "setting"),
        text(set, "from"),
        text(set, "to")
    )
}

// The kinds put first, as last said.
pub fn first(rows: &[Value], set: &Value) -> Vec<String> {
    let said = rows
        .iter()
        .rfind(|r| is(r, "first") && r["trial"] == set["trial"])
        .unwrap_or(set);
    said["first"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|k| k.as_str().map(str::to_owned))
        .collect()
}

// The other settings set within a trial's span, oldest first.
pub fn changes<'a>(rows: &'a [Value], set: &'a Value) -> impl Iterator<Item = &'a Value> {
    let (from, to) = (at(set), look_at(set));
    sets(rows).filter(move |c| c["setting"] != set["setting"] && (from..to).contains(&at(c)))
}

// What a change does to a trial, who says so and why.
pub struct Stand {
    pub spoils: bool,
    pub why: String,
    pub answered: bool,
}

// The answer given for `change` after it was made, the last one; else the sheet's own.
// PROCESS: SETTING_CHANGED_WITHOUT_TASK.trial_looked_at
pub fn stand(rows: &[Value], set: &Value, change: &Value, sheet: &Sheet) -> Stand {
    let given = rows.iter().rfind(|r| {
        is(r, "answer")
            && r["trial"] == set["trial"]
            && r["change"] == change["setting"]
            && at(r) >= at(change)
    });
    if let Some(a) = given {
        return Stand {
            spoils: a["is"] == "spoils",
            why: text(a, "why").to_owned(),
            answered: true,
        };
    }
    let named = sheet.affected_by(text(change, "setting"));
    Stand {
        spoils: named.is_some(),
        why: named.map_or_else(
            || "the sheet does not name it as affecting a trial".to_owned(),
            str::to_owned,
        ),
        answered: false,
    }
}

// The hours before a set that its trial is compared with: as many as the span, or since the setting itself, or one that affects its
// trial, last moved inside them, less that move's own warm-up.
pub fn before(rows: &[Value], set: &Value, sheet: &Sheet) -> Period {
    let to = at(set);
    let from = to - sheet.hours * 3600.0;
    let moved = sets(rows)
        .filter(|s| {
            s["setting"] == set["setting"] || sheet.affected_by(text(s, "setting")).is_some()
        })
        .map(at)
        .filter(|t| (from..to).contains(t))
        .fold(f64::NEG_INFINITY, f64::max);
    (from.max((moved + WARM_H * 3600.0).min(to)), to)
}

// The hours after a set that its trial is judged on, its warm-up left out.
pub fn after(set: &Value) -> Period {
    (at(set) + WARM_H * 3600.0, look_at(set))
}
