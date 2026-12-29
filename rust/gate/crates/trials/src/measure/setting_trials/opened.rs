// `measure trials began`: the step each command that sets a setting runs once the value is written and before its commit. What was set is
// what differs between the record and HEAD's, so no command has to say it, and one that sets two opens two trials.
//
// It holds nothing up: the value stands whatever it finds, the recipe asks for no exit of it, and the sheets' commands over the hours
// before run as a process of their own.

use std::fmt::Write as _;
use std::path::Path;

use karo_gate_core::record::repo::{git_out, git_show};
use karo_lane_facts::knobs;
use karo_lane_facts::knobs::list::{Place as Judged, LIST};
use karo_lane_facts::watch_filing::Filing;
use karo_text::layout::Layout;
use karo_text::settings_file::{committed, entries, STEP_BACK as STEP_BACK_FILE, SWITCHES};
use serde_json::{json, Map, Value};

use super::record::{self, append, at, look_at, said, text};
use super::sheet::{Sheet, GENERAL};
use super::Place;
use crate::measure::how_sure::stamp;

// The hourly step-back, whose record is a file of its own and whose place is a line of the settings' index.
const STEP_BACK: &str = "step-back";
const STEP_BACK_DEFAULT: &str = "on";
const INDEX: &str = ".settings/CLAUDE.md";
const KINDS: [&str; 3] = ["compiled", "documentation", "research"];

// A setting that the record holds at another value than HEAD's.
struct Moved {
    setting: String,
    from: String,
    entry: Value,
}

// The entries of `file` as it stands and as HEAD has it.
fn both(tree: &Path, file: &str) -> [Map<String, Value>; 2] {
    let now = std::fs::read_to_string(tree.join(file)).ok();
    [
        now.and_then(|t| entries(&t).ok()).unwrap_or_default(),
        committed(file, |p| git_show(tree, "HEAD", p)).unwrap_or_default(),
    ]
}

// The value a setting has with no entry; none where nothing names the setting any more.
fn default_of(tree: &Path, setting: &str) -> Option<String> {
    if setting == STEP_BACK {
        return Some(STEP_BACK_DEFAULT.to_owned());
    }
    knobs::knob(tree, setting).ok().map(|k| k.default)
}

// `setting` where `now`, its entry as it stands, holds another value than `head`, its entry in the last commit. A setting put back at its
// default has no entry left to say when, by whom and why, so those are this set's: `utc`, git's user and `why`.
fn set_since(
    tree: &Path,
    setting: &str,
    [now, head]: [Option<&Value>; 2],
    (why, utc): (&str, &str),
) -> Option<Moved> {
    let state = |e: Option<&Value>| Some(e?.get("state")?.as_str()?.to_owned());
    let default = default_of(tree, setting);
    let to = state(now).or_else(|| default.clone())?;
    let from = state(head).or(default).unwrap_or_else(|| "?".to_owned());
    let entry = match now.filter(|_| state(now).is_some()) {
        Some(entry) => entry.clone(),
        None => json!({
            "state": to, "why": why, "utc": utc,
            "who": git_out(tree, &["config", "user.name"]).trim(),
        }),
    };
    (to != from).then(|| Moved {
        setting: setting.to_owned(),
        from,
        entry,
    })
}

// What was set in `tree` since its last commit, `by` the reason and time of the set.
fn moved(tree: &Path, by: (&str, &str)) -> Vec<Moved> {
    let [now, head] = both(tree, SWITCHES);
    let gone = head.keys().filter(|k| !now.contains_key(*k));
    let mut found: Vec<Moved> = now
        .keys()
        .chain(gone)
        .filter_map(|s| set_since(tree, s, [now.get(s), head.get(s)], by))
        .collect();
    let [now, head] = both(tree, STEP_BACK_FILE).map(Value::Object);
    found.extend(set_since(tree, STEP_BACK, [Some(&now), Some(&head)], by));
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
            "- `step-back.toml`".to_owned(),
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
        .filter(|n| knobs::knob(tree, n).is_ok_and(|k| matches!(k.place, Some(Judged::Sheet(_)))))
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
        title: format!("the setting {setting} was set a second time through the general sheet: write .settings/sheets/{setting}.md, what a value of it is judged by, and turn its place to sheet"),
        note: format!("make trials SET={setting} lists its sets"),
        asks: "It is done when make tiers shows its place as a sheet; .settings/sheets/CLAUDE.md says what a sheet holds.".to_owned(),
        ..Filing::default()
    }
}

// The command that ends in `target`, let go at once: its words go to a file, since a pipe held open would hold the caller.
fn apart(target: &str) -> String {
    format!("mkdir -p \"$KARO_TRIALS\" && setsid -f nice -n 10 make -s {target} > \"$KARO_TRIALS/figures.out\" 2>&1 < /dev/null")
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
        "look_at": stamp(karo_os::iso::epoch(utc) + sheet.hours * 3600.0),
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
        let _ = writeln!(out, "This setting has no sheet: {setting} is judged by the general one (.settings/sheets/general.md).");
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
    let to = text(&new, "to");
    let to = to.parse::<f64>().map_or("", |_| to);
    // PROCESS: SETTING_CHANGED_WITHOUT_TASK.result_stands_while_near
    let known = super::settled::list(place, setting, to, "", at(&new));
    out.push_str(
        &known.unwrap_or_else(|why| format!("What is settled of {setting} was not read: {why}\n")),
    );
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
pub fn began(place: &Place, first: &str, by: (&str, &str)) -> (String, String) {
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
    let moved = moved(&place.tree, by);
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
