// PROCESS: `POOL_TREES_KEPT_BUSY.runner_dispatches`
// A RUN-LIST BUILDER THAT STOPPED BEFORE BUILDING, TOO EARLY (499 T73): where an ended run-list builder's report STATE says
// `stopped before building` for any reason but `already built` (a withdrawal, its box ticked), the runner logs one
// [`l7r_queue::builder_queue::policy::early::EARLY`] move naming the task, the reason and what its STATE says lifts it - `not before
// <utc>` (`until`) and `until <feature> T<n> lands` or `until r<n> lands`, a lane repair (`after`), each where it says so - and briefs it no more in its held tree
// (`super::resume`); the ranking then passes the task over, said with why, till that reason can have changed (the queue crate's
// `policy::early`), so neither the runner's walk nor `make builder-next` offers it again at once. WHY: on 2026-12-21 the runner
// briefed 499 T63 three times in 7 minutes (02:07Z to 02:15Z), each builder stopping before building for the same reason.

use std::path::Path;

use serde_json::{json, Value};

use l7r_queue::builder_queue::policy::early::EARLY;

use crate::{log, moves};

// The words of a STATE that say its builder stopped before building.
const STOPPED: &str = "stopped before building";

// The most characters of the reason the move keeps: a line's worth, said in each pass.
// PROCESS: NONE
const WHY_CHARS: usize = 240;

// The hold report `text` makes of task `name` (the module's doc), logged under `common` at `now`; whether one was.
#[must_use]
pub fn held(common: &Path, now: &str, name: &str, text: Option<&str>) -> bool {
    let Some(mv) = of(name, text) else {
        return false;
    };
    log::append(common, now, moves::MOVE, &mv).is_ok()
}

// The [`EARLY`] move report `text` makes of task `name`, none where its STATE does not say it stopped before building or says it
// was already built.
#[must_use]
pub fn of(name: &str, text: Option<&str>) -> Option<Value> {
    let state = text?
        .lines()
        .find_map(|l| l.trim().strip_prefix("STATE:"))?
        .trim();
    let lower = state.to_lowercase();
    let at = lower.find(STOPPED)?;
    if lower.contains("already built") {
        return None;
    }
    let rest = &state[at + STOPPED.len()..];
    let why: String = rest
        .split(';')
        .next()
        .unwrap_or_default()
        .trim_start_matches([':', ',', ' '])
        .trim()
        .chars()
        .take(WHY_CHARS)
        .collect();
    let mut mv = json!({"move": EARLY, "task": name, "why": why});
    if let Some(u) = until(&lower) {
        mv["until"] = json!(u);
    }
    if let Some(a) = after(state) {
        mv["after"] = json!(a);
    }
    Some(mv)
}

// The time after `not before` in the lowercased STATE `lower`, as a UTC stamp: `2026-12-22T01:00Z`, or its date and time apart
// (`2026-12-22 01:00Z`), its zone given.
fn until(lower: &str) -> Option<String> {
    let (_, rest) = lower.split_once("not before ")?;
    let words: Vec<&str> = rest
        .split_whitespace()
        .take(2)
        .map(|w| w.trim_end_matches([',', ';', ')', '.']))
        .collect();
    let joined = words.join("T");
    // a time with its zone alone: a bare date or a naive time would be read in the host's own zone
    let t = [joined.as_str(), words.first().copied().unwrap_or_default()]
        .into_iter()
        .map(str::to_uppercase)
        .filter(|w| l7r_base::iso::moment(w).is_some_and(|(_, zone)| zone.is_some()))
        .find_map(|w| l7r_base::iso::parse(&w))?;
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a time past the epoch, in whole seconds"
    )]
    Some(l7r_base::iso::utc(t as u64))
}

// The task of `until <feature> T<n> lands` in the STATE `state`, `<feature> T<n>`, or the lane repair of `until r<n> lands`, `r<n>`.
fn after(state: &str) -> Option<String> {
    let words: Vec<&str> = state
        .split_whitespace()
        .map(|w| w.trim_end_matches([',', ';', ')', '.']))
        .collect();
    let numbered = |w: &str, p: char| {
        w.strip_prefix(p)
            .is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))
    };
    let until = |w: &str| w.eq_ignore_ascii_case("until");
    let task = words.windows(4).find_map(|w| {
        let feature = !w[1].is_empty() && w[1].bytes().all(|b| b.is_ascii_digit());
        (until(w[0]) && feature && numbered(w[2], 'T') && w[3] == "lands")
            .then(|| format!("{} {}", w[1], w[2]))
    });
    task.or_else(|| {
        words.windows(3).find_map(|w| {
            (until(w[0]) && numbered(w[1], 'r') && w[2] == "lands").then(|| w[1].to_owned())
        })
    })
}

#[cfg(test)]
mod tests;
