// What a builder's report puts to the session: its STATE and its FOR THE SESSION field, read.

use std::fmt::Write as _;

use super::steps::{self, RUNNER};

// How an item of the field opens that tells the session something and asks nothing of it: a fact, a warning, a part built elsewhere.
// It wakes no one and stands in the report and the lane's log alone. An item with no such opening asks, so a builder
// that forgets it costs a wake and never loses an ask.
// PROCESS: `COORDINATOR_KEPT_AWAKE.woken_only_to_act`
pub const NOTE: &str = "NOTE:";

// What a run builder's report `text` owes the session, as [`owed`] reads one that no hand-in turned back; an item for the runner is
// owed still, since nothing has taken it.
#[must_use]
pub fn owes(text: Option<&str>) -> Option<String> {
    owed(text, false, &mut |_| None)
}

// What a run builder's report `text` owes the session: none where the builder is done - its STATE says it handed in or stopped before
// building, or the pool's log does (`back`: its hand-in turned back, or its task closed) - and its FOR THE SESSION field asks nothing: `nothing owed`, `none`, a blank heading with
// no item under it, notes alone ([`NOTE`]), or steps the runner took ([`RUNNER`]). Else its items ([`session_of`]), or what is missing.
//
// `take` takes the step an item's words name, and says why where it did not (none: not tried). It is asked only of a builder that is
// done: another's task may be briefed again, which its step might undo. The step that gives a light builder's task to a Rust one
// ([`rust`]) is asked whatever STATE says, and one taken makes the builder done.
pub fn owed(
    text: Option<&str>,
    back: bool,
    take: &mut dyn FnMut(&str) -> Option<Result<(), String>>,
) -> Option<String> {
    let Some(text) = text else {
        return Some(super::handed_off::NO_REPORT.to_owned());
    };
    let state = text
        .lines()
        .map(str::trim)
        .find_map(|l| l.strip_prefix("STATE:").map(str::trim))
        .unwrap_or_default();
    let mut handed =
        back || says_handed_in(state, "handed in") || state.contains("stopped before building");
    let Some(mut items) = session_of(text) else {
        return Some(format!(
            "its report has no FOR THE SESSION line (STATE: {state})"
        ));
    };
    // whether an item stands still: its step untried, or not taken, with why
    let mut stands = |i: &mut String| {
        let Some(tried) = i.strip_prefix(RUNNER).and_then(&mut *take) else {
            return true;
        };
        if let Err(why) = &tried {
            let _ = write!(i, " (the runner could not: {why})");
        }
        tried.is_err()
    };
    if !handed {
        let named = items.len();
        items.retain_mut(|i| !rust(i) || stands(i));
        handed = items.len() < named;
    }
    if handed {
        items.retain_mut(stands);
    }
    let said = said(&items);
    match (handed, nothing(&items)) {
        (true, true) => None,
        (true, false) => Some(format!("FOR THE SESSION: {said}")),
        (false, _) => Some(format!("STATE: {state} - FOR THE SESSION: {said}")),
    }
}

// Whether STATE `state` says by `words` (`handed in`, or `handed in:` with its commit) that its builder handed in: one that says `not
// handed in: S2834 was reverted` (S2839, 2026-12-29) did not, and was read as done, its tree left with no one to take it up.
// PROCESS: `POOL_TREES_KEPT_BUSY.too_early_held_off`
pub(super) fn says_handed_in(state: &str, words: &str) -> bool {
    let lower = state.to_lowercase();
    lower.match_indices(words).any(|(at, _)| {
        let mut before = lower[..at]
            .split_whitespace()
            .rev()
            .skip_while(|w| *w == "yet");
        !matches!(before.next(), Some("not" | "never" | "nothing"))
    })
}

// Whether item `i` is the step that gives a light builder's task to a Rust builder.
fn rust(i: &str) -> bool {
    i.strip_prefix(RUNNER)
        .is_some_and(|w| steps::of(w) == Some(steps::Step::Rust))
}

// Whether report `text` names that step.
#[must_use]
pub fn gives_back(text: &str) -> bool {
    session_of(text).is_some_and(|items| items.iter().any(|i| rust(i)))
}

// The notes of a report `text`, joined by ` | `, for the line of an end that owes nothing; none where it asks something or holds no note.
#[must_use]
pub fn notes(text: Option<&str>) -> Option<String> {
    let items = session_of(text?)?;
    let items: Vec<String> = items
        .into_iter()
        .filter(|i| !i.starts_with(RUNNER))
        .collect();
    let notes: Vec<&str> = items.iter().filter_map(|i| note(i)).collect();
    (nothing(&items) && !notes.is_empty()).then(|| notes.join(" | "))
}

// The words of the item `i` where it is a note.
fn note(i: &str) -> Option<&str> {
    i.strip_prefix(NOTE).map(str::trim)
}

// Whether the items of a FOR THE SESSION field ask for nothing.
fn nothing(items: &[String]) -> bool {
    items.iter().all(|i| {
        i.starts_with("nothing owed") || i.trim_end_matches('.') == "none" || note(i).is_some()
    })
}

// The items as one line.
fn said(items: &[String]) -> String {
    if items.is_empty() {
        "none".to_owned()
    } else {
        items.join(" | ")
    }
}

// Whether report `text` has a FOR THE SESSION field that asks for nothing.
#[must_use]
pub fn nothing_asked(text: &str) -> bool {
    session_of(text).is_some_and(|i| nothing(&i))
}

// Whether report `text` puts something to the session: its FOR THE SESSION field holds an item that asks.
#[must_use]
pub fn asks(text: &str) -> bool {
    session_of(text).is_some_and(|i| !nothing(&i))
}

// The items of the FOR THE SESSION field of report `text`, none where it has no such heading: the heading's own words, split at
// ` | `, and each line under it (a leading `- ` or `* ` cut) up to a blank line past the first item or the next field's heading
// (`CANDIDATES:`). Builders often list their items under a blank heading, and a wake that quoted the heading alone would say nothing.
// Each line is an item of its own, so that an ask under a note is never read as more of the note.
fn session_of(text: &str) -> Option<Vec<String>> {
    let mut lines = text.lines().map(str::trim);
    let own = lines
        .find_map(|l| l.strip_prefix("FOR THE SESSION:"))?
        .trim();
    let heading = |l: &str| {
        !l.starts_with(NOTE)
            && !l.starts_with(RUNNER)
            && l.split_once(':').is_some_and(|(h, _)| {
                !h.is_empty() && h.chars().all(|c| c.is_ascii_uppercase() || c == ' ')
            })
    };
    let under = lines
        .skip_while(|l| own.is_empty() && l.is_empty())
        .take_while(|l| !l.is_empty() && !heading(l))
        .map(|l| l.trim_start_matches(['-', '*']).trim());
    let items = own.split(" | ").map(str::trim).chain(under);
    Some(items.filter(|i| !i.is_empty()).map(str::to_owned).collect())
}
