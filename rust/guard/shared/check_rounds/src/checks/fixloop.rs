// Sends a quote-check fix that keeps failing to the round arbiter. It counts, per footnote, the rounds in a row that flagged it with its
// text changed between them, beside the round counter, which counts a page's rounds.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::Path;
use std::sync::LazyLock;

use fancy_regex::Regex;
use serde_json::{json, Map, Value};

use super::arbiter;
use super::rounds::{home_rulings, unit_rulings};
use super::{map_mut, text};

// A footnote flagged in this many rounds in a row, changed between them, is held at its next, as the round cap holds a page at its third
// round.
// PROCESS: ROUND_ARBITER_RULES_AT_TRIPWIRE.quote_fix_held
const HOLD_AT: u64 = 2;

fn re(pattern: &str) -> Regex {
    l7r_text::regex::build(pattern).unwrap_or_else(|e| unreachable!("{e}"))
}

static FLAG: LazyLock<Regex> = LazyLock::new(|| {
    re(r"(?<!\d )\b(?:NOT-READABLE|DIFFERS|NOT-ON-PAGE|PARTIAL|DOES-NOT-SUPPORT)\b")
});
static OUTSIDE: LazyLock<Regex> =
    LazyLock::new(|| re(r"(?m)^#*\s*\**OUTSIDE THE CHANGE\**\s*:?\s*$"));
static NOTE_UNIT: LazyLock<Regex> =
    LazyLock::new(|| re(r"(?m)^unit: quote-check:(\S+#\S+) (\S+)$"));

// `{<stem>#<key>: fingerprint}` of the quote-check footnotes a bundle carries.
#[must_use]
pub fn notes_of(manifest: &str) -> BTreeMap<String, String> {
    NOTE_UNIT
        .captures_iter(manifest)
        .map_while(Result::ok)
        .filter(|c| !c[1].ends_with("#unfootnoted"))
        .map(|c| (c[1].to_owned(), c[2].to_owned()))
        .collect()
}

fn key_pattern(note: &str) -> Regex {
    let key = note.split_once('#').map_or("", |(_, k)| k);
    re(&format!(r"(?<![\w-]){}(?![\w-])", fancy_regex::escape(key)))
}

// `({flagged footnote: its first flagged line}, the footnotes named and never flagged)`.
#[must_use]
pub fn read_reply(reply: &str, notes: &[String]) -> (BTreeMap<String, String>, BTreeSet<String>) {
    let body = OUTSIDE
        .find(reply)
        .ok()
        .flatten()
        .map_or(reply, |m| &reply[..m.start()]);
    let lines: Vec<&str> = body.lines().collect();
    let start = lines
        .iter()
        .position(|ln| !ln.trim().is_empty())
        .map_or(lines.len(), |i| i + 1);
    let keys: HashMap<&str, Regex> = notes.iter().map(|n| (n.as_str(), key_pattern(n))).collect();
    let mut flagged: BTreeMap<String, String> = BTreeMap::new();
    let mut named: BTreeSet<String> = BTreeSet::new();
    for ln in lines.iter().skip(start) {
        let hits: Vec<&str> = keys
            .iter()
            .filter(|(_, k)| k.is_match(ln).unwrap_or(false))
            .map(|(n, _)| *n)
            .collect();
        named.extend(hits.iter().map(|n| (*n).to_owned()));
        if !hits.is_empty() && FLAG.is_match(ln).unwrap_or(false) {
            let shown: String = ln
                .split_whitespace()
                .collect::<Vec<_>>()
                .join(" ")
                .chars()
                .take(200)
                .collect();
            for n in hits {
                flagged.entry(n.to_owned()).or_insert_with(|| shown.clone());
            }
        }
    }
    let passed = named
        .into_iter()
        .filter(|n| !flagged.contains_key(n))
        .collect();
    (flagged, passed)
}

// Count a returned quote-check reading's flags, once (the caller's `rounded` guard).
pub fn returned(state: &mut Value, d: &Value, reply: &str) {
    let notes: BTreeMap<String, String> = d
        .get("quote_notes")
        .and_then(Value::as_object)
        .map(|m| {
            m.iter()
                .map(|(k, v)| (k.clone(), v.as_str().unwrap_or("").to_owned()))
                .collect()
        })
        .unwrap_or_default();
    if text(d, "check") != "quote-check" || notes.is_empty() || reply.trim().is_empty() {
        return;
    }
    let names: Vec<String> = notes.keys().cloned().collect();
    let (flagged, passed) = read_reply(reply, &names);
    let fl = map_mut(state, "flags");
    for (n, line) in flagged {
        let fp = notes[&n].clone();
        let prev = fl.get(&n).cloned().unwrap_or(Value::Null);
        let prev_n = prev.get("n").and_then(Value::as_u64).unwrap_or(0);
        if prev_n == 0 {
            fl.insert(n, json!({"n": 1, "fp": fp, "lines": [line]}));
        } else if text(&prev, "fp") != fp {
            let mut lines: Vec<Value> = prev
                .get("lines")
                .and_then(Value::as_array)
                .cloned()
                .unwrap_or_default();
            lines.push(json!(line));
            let tail = lines.split_off(lines.len().saturating_sub(2));
            fl.insert(n, json!({"n": prev_n + 1, "fp": fp, "lines": tail}));
        } else if let Some(row) = fl.get_mut(&n) {
            let mut lines: Vec<Value> = row
                .get("lines")
                .and_then(Value::as_array)
                .cloned()
                .unwrap_or_default();
            lines.pop();
            lines.push(json!(line));
            row["lines"] = Value::Array(lines);
        }
    }
    for n in passed {
        fl.shift_remove(&n);
    }
}

fn next_round(root: &Path, rulings: &Map<String, Value>, unit: &str, counted: u64) -> u64 {
    let prefix = format!("round:{unit}@");
    let used = rulings
        .keys()
        .chain(arbiter::owed(root).keys())
        .filter(|t| t.starts_with(&prefix))
        .map(|t| arbiter::round_no(t))
        .max()
        .unwrap_or(0);
    HOLD_AT.max(counted).max(used) + 1
}

// The page a footnote stands on: `0105.drawing#bath` -> `q:0105`.
pub(crate) fn note_page(n: &str) -> String {
    let stem = n.split('#').next().unwrap_or(n);
    format!("q:{}", stem.split('.').next().unwrap_or(stem))
}

fn note_unit(n: &str) -> String {
    format!("quote-check|{}", note_page(n))
}

// The footnotes of `unit` flagged in `HOLD_AT` rounds in a row, each with its flag, whether the bundle carries them or not: one page's
// notes may go out in several bundles of one round. One `carried` with its text as it was flagged is left out: no fix was tried.
fn due(state: &Value, unit: &str, carried: &BTreeMap<String, String>) -> BTreeMap<String, Value> {
    let Some(all) = state.get("flags").and_then(Value::as_object) else {
        return BTreeMap::new();
    };
    all.iter()
        .filter(|(n, f)| {
            note_unit(n) == unit
                && f.get("n").and_then(Value::as_u64).unwrap_or(0) >= HOLD_AT
                && carried.get(*n).is_none_or(|fp| text(f, "fp") != fp)
        })
        .map(|(n, f)| (n.clone(), f.clone()))
        .collect()
}

// Take every ruled trigger of `unit` off the footnotes it was opened for, their counts begun again: at one after a `continue`, whose
// round counts toward the next hold, else at none.
fn clear_ruled(state: &mut Value, unit: &str, rulings: &Map<String, Value>) {
    let ruled: Vec<(String, u64)> = flag_trips(state)
        .iter()
        .filter(|(n, _)| note_unit(n) == unit)
        .filter_map(|(n, t)| {
            let ruling = text(rulings.get(t.as_str()?)?, "ruling");
            Some((n.clone(), u64::from(ruling == "continue")))
        })
        .collect();
    for (n, count) in ruled {
        flag_trips(state).shift_remove(&n);
        if let Some(f) = flags(state).and_then(|fl| fl.get_mut(&n)) {
            f["n"] = json!(count);
        }
    }
}

// What the round arbiter reads of the footnotes one trigger holds.
fn detail_of(held: &BTreeMap<String, Value>) -> String {
    let each: Vec<String> = held
        .iter()
        .map(|(n, f)| {
            let lines: Vec<&str> = f
                .get("lines")
                .and_then(Value::as_array)
                .map(|a| a.iter().filter_map(Value::as_str).collect())
                .unwrap_or_default();
            format!("{n} in {} rounds: {}", f["n"], lines.join(" | "))
        })
        .collect();
    format!("{} footnote(s) flagged by quote-check in rounds in a row, changed between them (feature 399), one ruling for all: {}", held.len(), each.join(" || "))
}

// The triggers `unit` owes a ruling before a bundle of `carried` goes out: the one open already, else one opened now for every footnote
// due. None where the bundle carries no footnote that is due.
fn owed_by(
    state: &mut Value,
    root: &Path,
    unit: &str,
    carried: &BTreeMap<String, String>,
    now: f64,
) -> BTreeSet<String> {
    let holds = |held: &BTreeMap<String, Value>| held.keys().any(|n| carried.contains_key(n));
    let tripped = carried
        .keys()
        .any(|n| note_unit(n) == unit && flag_trips(state).contains_key(n));
    // The rulings are read only for a unit that is held or about to be: a bundle can carry dozens of footnotes.
    if !tripped && !holds(&due(state, unit, carried)) {
        return BTreeSet::new();
    }
    let rulings = unit_rulings(state, root, unit, &l7r_text::env::opt);
    clear_ruled(state, unit, &rulings);
    let held = due(state, unit, carried);
    if !holds(&held) {
        return BTreeSet::new();
    }
    let open: BTreeSet<String> = held
        .keys()
        .filter_map(|n| flag_trips(state).get(n)?.as_str().map(str::to_owned))
        .collect();
    if !open.is_empty() {
        return open;
    }
    let counted = state
        .get("rounds")
        .and_then(|r| r.get(unit))
        .and_then(Value::as_u64)
        .unwrap_or(0);
    let trig = format!("round:{unit}@{}", next_round(root, &rulings, unit, counted));
    let detail = detail_of(&held);
    // Filed under the unit's home, where the round cap reads its ruling.
    let _ = match home_rulings(state, root, unit) {
        Some((h, _)) => arbiter::trip_under(root, &h, &trig, ("round", unit, &detail), &json!(now)),
        None => arbiter::trip(root, &trig, "round", unit, &detail, &json!(now), ""),
    };
    for n in held.into_keys() {
        flag_trips(state).insert(n, json!(trig));
    }
    BTreeSet::from([trig])
}

// The refusal for a quote-check bundle carrying a footnote whose fix keeps failing, or "": one trigger a unit and round, its ruling
// clearing every footnote it was opened for.
pub fn hold(state: &mut Value, root: &Path, check: &str, manifest: &str, now: f64) -> String {
    if check != "quote-check" {
        return String::new();
    }
    let carried = notes_of(manifest);
    let units: BTreeSet<String> = carried.keys().map(|n| note_unit(n)).collect();
    let owed: Vec<String> = units
        .iter()
        .flat_map(|u| owed_by(state, root, u, &carried, now))
        .collect();
    arbiter::refusal(&owed, Some(root))
}

fn flag_trips(state: &mut Value) -> &mut Map<String, Value> {
    map_mut(state, "flag_trips")
}

fn flags(state: &mut Value) -> Option<&mut Map<String, Value>> {
    state.get_mut("flags").and_then(Value::as_object_mut)
}

#[cfg(test)]
mod tests;
