// A RULING THAT HOLDS NEW WORK: the round arbiter's binding answer to a set-down ask, `ask:set-down-<feature>-...` in the feature's
// own rulings, ruled `continue` or `accept`, whose `what` says no new task starts ("451 starts no new task", "No other 449
// task starts"). While one holds, the idle check names no task of that feature, which would press the session against a binding
// ruling.
//
// Which ruling: the feature's NEWEST set-down ruling (its latest `utc`, the later line on a tie) decides, so a later ruling that
// sends the work on ("Do not set down. Resume the ports now") ends an earlier hold, and nothing else does - the hold ends through
// the door it came by, `make arbiter-ask`. A `make task-start` does not end it, and a start's own refusal never reads a hold, so a
// start the GM approved is never refused by one. A ruling whose trigger names another feature's number is that feature's, not this
// one's.
//
// What reads as a hold is a convention of ours: the arbiter writes free prose and no field says "holds", so the words are read, by
// [`HOLD`]'s forms. They take `Set 444 down now`, `Set feature 449 down now`, `Stop 405 and start no further 405 task` and `4. Then
// set down. The work resumes from the GM's reply`. They do not take `Do not set down`, `No set-down; the session goes on`, `T26 is
// NOT set down`, `Before setting the feature down, check ...`, a bare `Do not start T150-T158` (a hold of named tasks, not of new
// work: [`named`]) or `runs no make task-start` (a waiver for one landing).
//
// A RULING THAT HOLDS NAMED TASKS: the same ruling's do-not-start clause ([`NAMED_HOLD`]) holds each task it names, a range each
// member (`Do not start T150-T158`, `do not start T19's build`), never a task the ruling names elsewhere. The clause holds its
// tasks alone under a ruling that sends other work on. The idle check never names one, and is silent when only those are open. Its
// end is a feature hold's: a later set-down ruling.

use std::path::Path;
use std::sync::LazyLock;

use fancy_regex::Regex;
use serde_json::Value;

use super::re;
use karo_base::state::field;

// The words of a ruling that holds a feature's new work: no new, other or further task starts, or the feature set down.
static HOLD: LazyLock<Regex> = LazyLock::new(|| {
    re(concat!(
        r"(?i)\bstarts? no (?:new|other|further)\b[^.]*?\btasks?\b",
        r"|\bno (?:new|other|further) (?:\d{3} )?tasks? starts?\b",
        r"|\bstart no (?:new|other|further) (?:\d{3} )?tasks?\b",
        r"|\bset (?:feature )?\d{3} down\b",
        r"|\bthen set (?:it |the feature )?down\b",
    ))
});

// A do-not-start clause and the task ids it names, ranges and lists: `Do not start T150-T158`, `do not start T83`.
static NAMED_HOLD: LazyLock<Regex> = LazyLock::new(|| {
    re(concat!(
        r"(?i)\b(?:do not|don't|never) start ([ST]\d+[a-z]?(?:-[ST]\d+[a-z]?)?",
        r"(?:(?:\s*,\s*|\s+(?:and|or|nor)\s+)[ST]\d+[a-z]?(?:-[ST]\d+[a-z]?)?)*)",
    ))
});

// The feature number a set-down trigger names (`ask:set-down-449-...` -> 449); none for `ask:set-down-T26`.
static NAMED: LazyLock<Regex> = LazyLock::new(|| re(r"^ask:set-down-(\d{3})(?:-|$)"));

// `feature`'s newest set-down ruling ruled `continue` or `accept`, or None. A log that cannot be
// read holds nothing: a hold only silences a nudge, so failing open costs a nudge, never a refusal.
// Kept for a ranking, whose two holds of one ruling each ask it, and which reads every task's file.
pub(super) fn newest(root: &Path, feature: &str) -> Option<Value> {
    let at = root.join(feature);
    crate::builder_queue::memo::kept("newest ruling", &at, || read_newest(root, feature))
}

// [`newest`] read afresh.
fn read_newest(root: &Path, feature: &str) -> Option<Value> {
    let number = feature.split('-').next().unwrap_or(feature);
    let home = karo_records::features::spec_dir::dir(root, feature);
    let text = karo_records::features::rulings::text(&home);
    let log: Vec<Value> = text
        .lines()
        .filter_map(|l| serde_json::from_str(l).ok())
        .collect();
    let mut newest: Option<&Value> = None;
    for row in &log {
        let trigger = field(row, "trigger");
        let named = NAMED.captures(trigger).ok().flatten();
        if !trigger.starts_with("ask:set-down-") || named.is_some_and(|c| &c[1] != number) {
            continue;
        }
        if newest.is_none_or(|n| field(n, "utc") <= field(row, "utc")) {
            newest = Some(row);
        }
    }
    newest
        .filter(|n| matches!(field(n, "ruling"), "continue" | "accept"))
        .cloned()
}

// The trigger of the ruling that holds `feature`'s new work, or None. Kept for a ranking, each walk of which asks it of every
// feature.
// PROCESS: SESSION_SET_DOWN_CHECKED.held_unnamed
#[must_use]
pub fn held(root: &Path, feature: &str) -> Option<String> {
    let at = root.join(feature);
    crate::builder_queue::memo::kept("held", &at, || read_held(root, feature))
}

// [`held`] read afresh.
fn read_held(root: &Path, feature: &str) -> Option<String> {
    let newest = newest(root, feature)?;
    HOLD.is_match(field(&newest, "what"))
        .unwrap_or(false)
        .then(|| field(&newest, "trigger").to_owned())
}

// The tasks `feature`'s newest set-down ruling holds by name ([`NAMED_HOLD`]), each range's every member; none where it holds none.
// PROCESS: SESSION_SET_DOWN_CHECKED.held_unnamed
#[must_use]
pub fn named(root: &Path, feature: &str) -> Vec<String> {
    let Some(newest) = newest(root, feature) else {
        return Vec::new();
    };
    NAMED_HOLD
        .captures_iter(field(&newest, "what"))
        .map_while(Result::ok)
        .flat_map(|c| karo_event_log::agents::task_ids(&c[1]))
        .collect()
}
