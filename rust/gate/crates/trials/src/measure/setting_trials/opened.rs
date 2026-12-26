// `measure trials began`: the step each command that sets a setting runs once the value is written and before its commit. What was set is
// what the record holds and HEAD's does not, so no command has to say it, and one that sets two opens two trials.
//
// It holds nothing up: the value stands whatever it finds, the recipe asks for no exit of it, and the sheets' commands over the hours
// before run as a process of their own.

use std::fmt::Write as _;
use std::path::Path;

use l7r_gate_core::record::repo::git_show;
use l7r_lane_facts::knobs;
use l7r_lane_facts::knobs::list::{Place as Judged, LIST};
use l7r_lane_facts::watch_filing::Filing;
use l7r_text::layout::Layout;
use l7r_text::settings_dir;
use serde_json::{json, Map, Value};

use super::record::{self, append, at, look_at, said, text};
use super::sheet::{Sheet, GENERAL};
use super::Place;
use crate::measure::how_sure::stamp;

const RECORD: &str = "docs/settings/switches.json";
// The hourly step-back, whose record is a file of its own and whose place is a line of the settings' index.
const STEP_BACK: &str = "step-back";
const STEP_BACK_FILE: &str = "docs/settings/step-back.json";
const INDEX: &str = "docs/settings/CLAUDE.md";
const KINDS: [&str; 3] = ["compiled", "documentation", "research"];

// A setting that the record holds at another value than HEAD's.
struct Moved {
    setting: String,
    from: String,
    entry: Value,
}

fn object(text: &str) -> Map<String, Value> {
    serde_json::from_str(text).unwrap_or_default()
}

// The entries of `file` as it stands and as HEAD has it.
fn both(tree: &Path, file: &str) -> [Map<String, Value>; 2] {
    let head = settings_dir::either(file, |p| git_show(tree, "HEAD", p));
    let now = std::fs::read_to_string(tree.join(file));
    [
        object(&now.unwrap_or_default()),
        object(&head.unwrap_or_default()),
    ]
}

// What was set in `tree` since its last commit.
fn moved(tree: &Path) -> Vec<Moved> {
    let mut found = Vec::new();
    let mut held = |setting: &str, entry: &Value, old: Option<&Value>| {
        let default = || knobs::knob(tree, setting).map_or_else(|_| "?".to_owned(), |k| k.default);
        let from = old
            .and_then(|e| e["state"].as_str())
            .map_or_else(default, str::to_owned);
        if entry["state"].as_str().is_some_and(|to| to != from) {
            found.push(Moved {
                setting: setting.to_owned(),
                from,
                entry: entry.clone(),
            });
        }
    };
    let [now, head] = both(tree, RECORD);
    for (setting, entry) in &now {
        held(setting, entry, head.get(setting));
    }
    let [now, head] = both(tree, STEP_BACK_FILE).map(Value::Object);
    held(STEP_BACK, &now, Some(&head));
    found
}

// `FIRST=`'s kinds, and the words among them that name none.
pub fn kinds(first: &str) -> (Vec<String>, Vec<String>) {
    first
        .split([' ', ','])
        .filter(|w| !w.is_empty())
        .map(str::to_owned)
        .partition(|w| KINDS.contains(&w.as_str()))
}

// `text` with `setting`'s place, a `never moved`, made `general`; none where its place is another.
fn placed(text: &str, setting: &str) -> Option<String> {
    let (row, open, close, general) = if setting == STEP_BACK {
        (
            "- `step-back.json`".to_owned(),
            "Its place - ",
            "\n",
            "general.",
        )
    } else {
        (
            format!("\n  \"{setting}\": {{"),
            "\"place\": \"",
            "\"",
            GENERAL,
        )
    };
    let row = text.find(&row)?;
    let from = row + text[row..].find(open)? + open.len();
    let to = from + text[from..].find(close)?;
    text[from..to]
        .starts_with("never moved:")
        .then(|| format!("{}{general}{}", &text[..from], &text[to..]))
}

// The place of a setting that was held never moved, now that it was: `general`. Whether it changed.
fn no_longer_still(tree: &Path, setting: &str) -> Result<bool, String> {
    let file = if setting == STEP_BACK { INDEX } else { LIST };
    let path = tree.join(file);
    let text = std::fs::read_to_string(&path).map_err(|e| format!("{file}: {e}"))?;
    let Some(new) = placed(&text, setting) else {
        return Ok(false);
    };
    std::fs::write(&path, new).map_err(|e| format!("{file}: {e}"))?;
    Ok(true)
}

// The values the other settings with sheets stand at.
fn others(tree: &Path, setting: &str) -> Value {
    let list = knobs::Knobs::of(tree);
    let names = list.iter().flat_map(knobs::Knobs::names);
    names
        .filter(|n| *n != setting)
        .filter(|n| knobs::knob(tree, n).is_ok_and(|k| k.place == Some(Judged::Sheet)))
        .filter_map(|n| Some((n.to_owned(), json!(knobs::value(tree, n).ok()?))))
        .collect::<Map<_, _>>()
        .into()
}

// The task for a sheet of its own, owed by a setting at its second set through the general one.
// PROCESS: SETTING_CHANGED_WITHOUT_TASK.trial_looked_at
fn owes_a_sheet(setting: &str) -> Filing {
    Filing {
        key: format!("sheet-{setting}"),
        mark: format!("the setting {setting} has no sheet"),
        title: format!("the setting {setting} was set a second time through the general sheet: write docs/settings/sheets/{setting}.md, what a value of it is judged by, and turn its place to sheet"),
        note: format!("make trials SET={setting} lists its sets"),
        asks: "It is done when make tiers shows its place as a sheet; docs/settings/sheets/CLAUDE.md says what a sheet holds.".to_owned(),
        ..Filing::default()
    }
}

// The command that ends in `target`, let go at once: its words go to a file, since a pipe held open would hold the caller.
fn apart(target: &str) -> String {
    format!("mkdir -p \"$L7R_TRIALS\" && setsid -f nice -n 10 make -s {target} > \"$L7R_TRIALS/figures.out\" 2>&1 < /dev/null")
}

fn minutes(seconds: f64) -> String {
    format!("{:.0} minutes", (seconds / 60.0).max(0.0))
}

// The running trials that a set of `setting` at `utc` falls into, each with its sheet's starting answer and the command that answers.
fn shown(tree: &Path, rows: &[Value], new: &Value) -> String {
    let mut out = String::new();
    let running = record::open(rows)
        .filter(|t| t["setting"] != new["setting"] && at(t) <= at(new) && at(new) < look_at(t));
    for t in running {
        let (name, change) = (text(t, "setting"), text(new, "setting"));
        let starting = Sheet::of(tree, name).map(|(_, sheet)| {
            let s = record::stand(rows, t, new, &sheet);
            let word = if s.spoils { "spoils it" } else { "goes on" };
            format!("{word} ({})", s.why)
        });
        let _ = writeln!(
            out,
            "A TRIAL IS RUNNING: {}, set {}, looked at {}. Does this change of {change} spoil it, or is it not enough to matter? Unanswered: {}.\n  answer until the look: make trials SET={name} CHANGE={change} IS=<spoils|goes-on> WHY=\"<reason>\"",
            said(t),
            text(t, "utc"),
            text(t, "look_at"),
            starting.unwrap_or_else(|why| format!("not known, {why}"))
        );
    }
    out
}

// One set's trial opened: its line written, the older trial of its setting closed, its figures started. What is said of it.
fn open(place: &Place, moved: &Moved, first: &[String]) -> Result<String, String> {
    let (tree, log) = (&place.tree, record::log(&place.common));
    let rows = record::lines(&log);
    let (setting, utc) = (moved.setting.as_str(), text(&moved.entry, "utc"));
    let trial = format!("{setting}@{utc}");
    if record::sets(&rows).any(|s| s["trial"] == *trial) {
        return Ok(String::new());
    }
    let was_still = no_longer_still(tree, setting)?;
    let (page, sheet) = Sheet::of(tree, setting)?;
    let new = json!({
        "event": "set", "trial": trial, "setting": setting, "utc": utc,
        "from": moved.from, "to": moved.entry["state"], "why": moved.entry["why"], "who": moved.entry["who"],
        "first": first, "sheet": page, "others": others(tree, setting),
        "look_at": stamp(l7r_os::iso::epoch(utc) + sheet.hours * 3600.0),
    });
    let mut out = String::new();
    for old in record::open(&rows).filter(|s| s["setting"] == setting && look_at(s) > at(&new)) {
        let why = format!(
            "{setting} was set again after {}",
            minutes(at(&new) - at(old))
        );
        append(
            &log,
            &json!({"event": "look", "trial": old["trial"], "utc": utc, "word": "NOT JUDGED", "why": why}),
        )?;
        let _ = writeln!(out, "The trial of {} ends, not judged: {why}.", said(old));
    }
    append(&log, &new)?;
    let general = page == GENERAL;
    if was_still {
        let _ = writeln!(
            out,
            "{setting} was held never to be moved: its place is the general sheet from now on."
        );
    }
    if general {
        let _ = writeln!(out, "This setting has no sheet: {setting} is judged by the general one (docs/settings/sheets/general.md).");
        let before =
            record::sets(&rows).filter(|s| s["setting"] == setting && s["sheet"] == GENERAL);
        if before.count() == 1 {
            let kept = owes_a_sheet(setting).keep(&place.common);
            kept.map_err(|e| format!("the task for its sheet was not filed: {e}"))?;
            out.push_str(
                "It is its second set so: a task for a sheet of its own is filed by itself.\n",
            );
        }
    }
    let put = if first.is_empty() {
        format!("No kind of task is put first: the total judges, and a squeeze is told. Otherwise: make trials SET={setting} FIRST=\"<compiled|documentation|research>\"")
    } else {
        format!("Put first: {}", first.join(", "))
    };
    let _ = writeln!(
        out,
        "TRIAL: {}, looked at {} by itself. {put}.",
        said(&new),
        text(&new, "look_at")
    );
    out.push_str(&shown(tree, &rows, &new));
    // the look runs whatever these did not leave
    if !place.run(&apart(&format!("trial-figures SET='{setting}' AT='{utc}'"))) {
        out.push_str(
            "The figures of the hours before could not be started: the look takes them.\n",
        );
    }
    Ok(out)
}

// What was set in the tree, each its trial, and what is said of them; an error where one could not be opened, the others opened.
// PROCESS: SETTING_CHANGED_WITHOUT_TASK.trial_looked_at
pub fn began(place: &Place, first: &str) -> (String, String) {
    let (mut out, mut failed) = (String::new(), String::new());
    if place.tree != Layout::from_common(&place.common).switch_home() {
        return (out, failed);
    }
    let (first, unread) = kinds(first);
    if !unread.is_empty() {
        let _ = writeln!(
            out,
            "FIRST= names no kind by {}: compiled, documentation or research.",
            unread.join(", ")
        );
    }
    let moved = moved(&place.tree);
    if !moved.is_empty() {
        out.push('\n');
    }
    for m in moved {
        match open(place, &m, &first) {
            Ok(said) => out.push_str(&said),
            Err(why) => {
                let _ = writeln!(
                    failed,
                    "trials: {} is set, and its trial was not opened: {why}",
                    m.setting
                );
            }
        }
    }
    (out, failed)
}
