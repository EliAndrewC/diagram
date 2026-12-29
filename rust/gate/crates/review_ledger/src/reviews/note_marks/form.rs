// A mark's form: `note`, `state`, `by`, `utc`, its `evidence` and what its state needs. The same form is read from the command, from a
// batch file and by `make coverage-bundle`.

use std::collections::BTreeSet;

use serde_json::Value;

use super::{list, text};

// Each state and the words `make note-marks` gives it, in the order it prints them.
pub const STATES: [(&str, &str); 7] = [
    ("full", "addressed in full"),
    ("unmeasured", "addressed, not measured"),
    ("partly", "partly addressed"),
    ("not-begun", "not begun"),
    ("waits", "waits"),
    ("overtaken", "overtaken or declined"),
    ("no-ask", "asks for nothing"),
];
// What a rest that can be done now would be.
const AS: [&str; 5] = ["rule", "text", "question", "list", "tool"];
const TEXTS: [&str; 10] = [
    "note", "state", "by", "utc", "figure", "left", "as", "why", "on", "by_note",
];
const MORE_TEXTS: [&str; 2] = ["quote", "carried_by"];
const LISTS: [&str; 2] = ["evidence", "touches"];

// Whether a mark says its note is addressed whole, measured or not.
#[must_use]
pub fn addressed(mark: &Value) -> bool {
    matches!(text(mark, "state"), "full" | "unmeasured")
}

// `2026-12-25T20:36:12Z`: such times compare as their texts do.
fn is_utc(s: &str) -> bool {
    let form = "0000-00-00T00:00:00Z";
    s.len() == form.len()
        && s.chars().zip(form.chars()).all(
            |(c, f)| {
                if f == '0' {
                    c.is_ascii_digit()
                } else {
                    c == f
                }
            },
        )
}

// What a `waits` names: the reviewer, a question for the GM, a feature's requirement or a task.
fn is_wait(on: &str) -> bool {
    let number = |s: &str| !s.is_empty() && s.chars().all(|c| c.is_ascii_digit());
    let feature = |s: &str| s.strip_prefix('F').is_some_and(number);
    let requirement = on
        .split_once(" FR-")
        .is_some_and(|(f, n)| feature(f) && number(n));
    on == "reviewer"
        || on
            .strip_prefix("GM: ")
            .is_some_and(|q| !q.trim().is_empty())
        || karo_text::py_text::is_standalone(on)
        || requirement
        || on
            .split_once('.')
            .is_some_and(|(f, t)| feature(f) && karo_text::py_text::is_feature_task(t))
}

// What a mark is judged against: the ledger's ids, the time now, and a finder for its evidence and for a file.
pub struct Against<'a> {
    pub notes: &'a BTreeSet<String>,
    pub now: &'a str,
    pub find: &'a dyn Fn(&str) -> Result<(), String>,
}

// The keys of `mark` that are no field of a mark, or not of its field's type.
fn keys(mark: &Value, out: &mut Vec<String>) {
    for (key, v) in mark.as_object().into_iter().flatten() {
        let k = key.as_str();
        if TEXTS.contains(&k) || MORE_TEXTS.contains(&k) {
            if v.as_str().is_none_or(|s| s.trim().is_empty()) {
                out.push(format!("{k} is no text"));
            }
        } else if LISTS.contains(&k) {
            // an empty list is one the mark does not have: whether its state may lack it is asked below
            let words = v.as_array();
            if !words.is_some_and(|a| a.iter().all(|w| w.as_str().is_some_and(|s| !s.is_empty()))) {
                out.push(format!("{k} is no list of words"));
            }
        } else {
            out.push(format!("{k} is no field of a mark"));
        }
    }
}

// What the mark's state needs and it does not hold.
fn needs(mark: &Value, against: &Against<'_>, out: &mut Vec<String>) {
    let empty = |v: &Value| v.as_array().is_some_and(Vec::is_empty);
    let has = |k: &str| mark.get(k).is_some_and(|v| !empty(v));
    let state = text(mark, "state");
    let mut want = |k: &str, what: &str| {
        if !has(k) {
            out.push(format!("{state} needs {k}: {what}"));
        }
    };
    match state {
        "full" => want("evidence", "what answers the note"),
        "unmeasured" => {
            want("evidence", "what answers the note");
            want("figure", "the figure that would settle it, or `none known`");
        }
        "partly" => {
            want("evidence", "what answers part of it");
            want("left", "what is left");
        }
        "not-begun" if !has("as") => {
            want("why", "why it cannot be done now, or `as` and `touches`");
        }
        "waits" => want("on", "what it waits on"),
        "overtaken" => {
            want("by_note", "the later note, or the file of his later words");
            want("quote", "his later words");
        }
        "no-ask" => want("why", "a record, a figure or a correction of what"),
        "not-begun" => {}
        _ => {
            let all: Vec<&str> = STATES.iter().map(|(s, _)| *s).collect();
            out.push(format!("state `{state}` is none of {}", all.join(", ")));
        }
    }
    if has("as") != has("touches") {
        out.push(
            "as and touches go together: what the rest would be, and the files it changes"
                .to_owned(),
        );
    }
    if has("as") && !AS.contains(&text(mark, "as")) {
        out.push(format!(
            "as `{}` is none of {}",
            text(mark, "as"),
            AS.join(", ")
        ));
    }
    let on = text(mark, "on");
    if has("on") && !is_wait(on) {
        out.push(format!("on `{on}` names nothing to wait on - reviewer, GM: <the question>, F529 FR-007, F528.T12 or S123"));
    }
    let known = |id: &str| against.notes.contains(id);
    let by_note = text(mark, "by_note");
    if has("by_note") && !known(by_note) {
        if let Err(why) = (against.find)(by_note) {
            out.push(format!("by_note is no note, and no file: {why}"));
        }
    }
    let carried = text(mark, "carried_by");
    if has("carried_by") && !known(carried) {
        out.push(format!(
            "carried_by `{carried}` is no note of {}",
            super::super::coverage::LEDGER
        ));
    }
}

// PROCESS: REVIEWER_NOTE_NEVER_LOST.marks_in_shared_store
// Everything wrong with `mark` taken alone; empty where it stands.
#[must_use]
pub fn problems(mark: &Value, against: &Against<'_>) -> Vec<String> {
    if !mark.is_object() {
        return vec!["not one JSON object".to_owned()];
    }
    let mut out = Vec::new();
    keys(mark, &mut out);
    let note = text(mark, "note");
    if !against.notes.contains(note) {
        out.push(format!(
            "`{note}` is no note of {}",
            super::super::coverage::LEDGER
        ));
    }
    if text(mark, "by").is_empty() {
        out.push("no by: the task or session that set it".to_owned());
    }
    let utc = text(mark, "utc");
    if !is_utc(utc) {
        out.push(format!(
            "utc `{utc}` is no time such as 2026-12-25T20:36:12Z"
        ));
    } else if utc > against.now {
        out.push(format!("utc {utc} is later than now, {}", against.now));
    }
    needs(mark, against, &mut out);
    for word in list(mark, "evidence") {
        out.extend((against.find)(word).err());
    }
    out
}

// PROCESS: REVIEWER_NOTE_NEVER_LOST.marks_in_shared_store
// Why `mark` may not follow `last`, the note's mark before it: a note that was addressed whole and no longer is says why.
#[must_use]
pub fn lost(mark: &Value, last: Option<&Value>) -> Option<String> {
    let was = last.filter(|l| addressed(l))?;
    (!addressed(mark) && text(mark, "why").is_empty()).then(|| {
        format!(
            "it was {} and would be {} with no why: say why it is addressed no more",
            text(was, "state"),
            text(mark, "state")
        )
    })
}
