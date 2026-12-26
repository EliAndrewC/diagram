// PROCESS: `POOL_TREES_KEPT_BUSY.too_early_held_off`
// A RUN-LIST BUILDER THAT STOPPED BEFORE BUILDING, TOO EARLY: its report's STATE says `stopped before building` for any reason
// but `already built`, which is a withdrawal with its box ticked. Briefed again at once, the task would only stop another builder
// for the same reason. So the runner logs one [`l7r_queue::builder_queue::policy::early::EARLY`] move, does not brief the task
// again in its held tree (`super::resume`), and the ranking passes it over, saying why, until that reason can have changed (the
// queue crate's `policy::early`).
//
// The move names the task and the reason, and what the STATE says will lift the hold, where it says so: `not before <utc>`
// (`until`), or `until <feature> T<n> lands` or `until r<n> lands`, a lane repair (`after`). It keeps how the task itself reads then too
// (`reads`), so that a task changed since, its reason perhaps mended, is offered again at once.

use std::path::Path;

use serde_json::{json, Value};

use l7r_queue::builder_queue::policy::early::{reads, EARLY, READS};

use crate::{log, moves};

// The words of a STATE that say its builder stopped before building.
const STOPPED: &str = "stopped before building";

// The most characters of the reason the move keeps: a line's worth, since each pass of the ranking says it.
// PROCESS: NONE
const WHY_CHARS: usize = 240;

// Logs the hold that report `text` makes of task `name`, under `common` at `now`; whether there was one.
#[must_use]
pub fn held(common: &Path, now: &str, name: &str, text: Option<&str>) -> bool {
    let Some(mut mv) = of(name, text) else {
        return false;
    };
    if let Some(r) = reads(&l7r_lane_facts::knobs::clone_of(common), name) {
        mv[READS] = json!(r);
    }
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
        .filter(|w| l7r_os::iso::moment(w).is_some_and(|(_, zone)| zone.is_some()))
        .find_map(|w| l7r_os::iso::parse(&w))?;
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a time past the epoch, in whole seconds"
    )]
    Some(l7r_os::iso::utc(t as u64))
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
        let feature = l7r_text::names::is_key(w[1]);
        (until(w[0]) && feature && (numbered(w[2], 'T') || numbered(w[2], 'S')) && w[3] == "lands")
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
