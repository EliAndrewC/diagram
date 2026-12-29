// PROCESS: `POOL_TREES_KEPT_BUSY.too_early_held_off`
// A RUN-LIST BUILDER THAT STOPPED BEFORE BUILDING, TOO EARLY: its report's STATE says `stopped before building` for any reason
// but `already built`, which is a withdrawal with its box ticked. Briefed again at once, the task would only stop another builder
// for the same reason. So the runner logs one [`karo_queue::builder_queue::policy::early::EARLY`] move, does not brief the task
// again in its held tree (`super::resume`), and the ranking passes it over, saying why, until that reason can have changed (the
// queue crate's `policy::early`).
//
// So is one whose builder built it and waits on others (S1610): its STATE says `NOT met: <what is open>` and names what it waits for
// in the forms below. One that names nothing is briefed again at once, as any stop is. Its work stays in the tree it holds, where it is
// briefed again once the hold ends (the queue crate's `handout::idle::stopped`).
//
// The move names the task and the reason, and what the STATE says will lift the hold, where it says so: `not before <utc>`
// (`until`), or `until <feature> T<n> lands` or `until r<n> lands`, a lane repair, several of them listed (`after`), each landed once
// `develop` holds it; a bare `T<n>` is of the task's own feature. It keeps how the
// task itself reads then too (`reads`), so that a task changed since, its reason perhaps mended, is offered again at once.

use std::path::Path;

use serde_json::{json, Value};

use karo_queue::builder_queue::policy::early::{reads, AND, BUILT, EARLY, READS};

use crate::{log, moves};

// The words of a STATE that say its builder stopped before building.
const STOPPED: &str = "stopped before building";
// The words of one that say it stopped with something open.
const NOT_MET: &str = "not met";

// The most characters of the reason the move keeps: a line's worth, since each pass of the ranking says it.
// PROCESS: NONE
const WHY_CHARS: usize = 240;

// Logs the hold that report `text` makes of task `name`, under `common`; whether there was one. It bears the time it is written, never its
// pass's start: a pass that began before its builder's own brief would date the hold before that brief, which then ends it (S2031, S1929).
#[must_use]
pub fn held(common: &Path, name: &str, text: Option<&str>) -> bool {
    let Some(mut mv) = of(name, text) else {
        return false;
    };
    if let Some(r) = reads(&karo_lane_facts::knobs::clone_of(common), name) {
        mv[READS] = json!(r);
    }
    let written = karo_gate_core::record::repo::utc_now();
    log::append(common, &written, moves::MOVE, &mv).is_ok()
}

// The [`EARLY`] move report `text` makes of task `name`, none where its STATE does not say it stopped before building or built and
// waits ([`waiting`]), or says it was already built or handed in.
#[must_use]
pub fn of(name: &str, text: Option<&str>) -> Option<Value> {
    let state = text?
        .lines()
        .find_map(|l| l.trim().strip_prefix("STATE:"))?
        .trim();
    // ASCII alone, so that a place found in it is the same place in `state`
    let lower = state.to_ascii_lowercase();
    // one that handed in may tell of such a stop as its own work (S163)
    if lower.contains("already built") || super::asks::says_handed_in(state, "handed in:") {
        return None;
    }
    let stopped = lower.find(STOPPED).map(|at| at + STOPPED.len());
    let built = stopped.is_none();
    let from = stopped.or_else(|| waiting(name, &lower))?;
    let until = until(&lower[from..]);
    let after = after(name, &state[from..]);
    if built && until.is_none() && after.is_empty() {
        return None;
    }
    let why: String = state[from..]
        .split(';')
        .next()
        .unwrap_or_default()
        .trim_start_matches([':', ',', ' '])
        .trim()
        .chars()
        .take(WHY_CHARS)
        .collect();
    let mut mv = json!({"move": EARLY, "task": name, "why": why});
    if built {
        mv[BUILT] = json!(true);
    }
    if let Some(u) = until {
        mv["until"] = json!(u);
    }
    if !after.is_empty() {
        mv["after"] = json!(after.join(AND));
    }
    Some(mv)
}

// Where the reason starts in the lowercased STATE `lower` of a builder of task `name` that stopped with its work done but for what it
// waits on: after its `not met`. None where its hand-in was refused or met a conflict, or for a lane repair, which is never held off.
fn waiting(name: &str, lower: &str) -> Option<usize> {
    let not = super::repair_of(name).is_some()
        || lower.contains("refused:")
        || lower.contains("conflict:");
    lower
        .find(NOT_MET)
        .map(|at| at + NOT_MET.len())
        .filter(|_| !not)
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
        .filter(|w| karo_os::iso::moment(w).is_some_and(|(_, zone)| zone.is_some()))
        .find_map(|w| karo_os::iso::parse(&w))?;
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a time past the epoch, in whole seconds"
    )]
    Some(karo_os::iso::utc(t as u64))
}

// What the STATE `state` of a builder of task `name` waits for by name: the tasks and lane repairs between an `until` and its `land` or
// `lands`, as in `until 499 T56 lands` or `until S128, S164 and r673 land`; empty where no `until` reads whole so.
fn after(name: &str, state: &str) -> Vec<String> {
    // a standalone task's number is an `S`, so a bare `T<n>` of one names nothing
    let own = name
        .split_whitespace()
        .next()
        .filter(|f| karo_text::names::is_key(f) && *f != karo_text::names::STANDALONE);
    let words: Vec<&str> = state
        .split_whitespace()
        .map(|w| w.trim_end_matches([',', ';', ')', '.']))
        .collect();
    let from = |(i, w): (usize, &&str)| w.eq_ignore_ascii_case("until").then_some(i + 1);
    words
        .iter()
        .enumerate()
        .filter_map(from)
        .find_map(|i| listed(own, &words[i..]))
        .unwrap_or_default()
}

// The tasks and repairs `words` opens with, up to `land` or `lands`: `499 T56` (a further `T57` is the same feature's), `S128` or
// `standalone S128`, `F499.T56` and `r673`. A `T57` with no feature before it is of `feature`, the stopped task's own
// (532 T44's `until T70 lands`, 2026-12-29). None where another word stands among them, or none of them.
fn listed<'a>(mut feature: Option<&'a str>, words: &[&'a str]) -> Option<Vec<String>> {
    let numbered = |w: &str, p: char| {
        w.strip_prefix(p)
            .is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))
    };
    let mut out = Vec::new();
    for w in words {
        if matches!(*w, "land" | "lands") {
            return (!out.is_empty()).then_some(out);
        }
        if *w == "and" {
            continue;
        }
        if karo_text::names::is_key(w) {
            feature = Some(*w);
        } else if numbered(w, 'S') {
            out.push(format!("{} {w}", karo_text::names::STANDALONE));
        } else if numbered(w, 'r') {
            out.push((*w).to_owned());
        } else {
            let own = w.strip_prefix('F').and_then(|r| r.split_once('.'));
            let (f, t) = own.or_else(|| Some((feature?, *w)))?;
            if !(karo_text::names::is_key(f) && numbered(t, 'T')) {
                return None;
            }
            feature = Some(f);
            out.push(format!("{f} {t}"));
        }
    }
    None
}

#[cfg(test)]
mod tests;
