// The booking, cut at each day's end. A window is booked a UTC day at a time ([`cuts`]): a day's segments are made, booked and let go
// before the next day's, so what a long window holds of them is a day's. The days add up to the window's own booking ([`Part::add`]).
//
// What is open at a day's end is carried over it ([`Walk`]): an actor's calls not yet ended, the `Stop` it waits after, and a segment
// that runs on into the next day, booked in each day for its part there.
//
// A count is no time and does not add up: a run over midnight is one run, and a builder of two days one builder. So a part holds
// seconds alone, and what is counted is counted once over the whole window it is asked for ([`Part::whole`]).

use std::collections::{HashMap, HashSet};

use super::super::super::events::{is, or_s, Event, Raised, Word};
use super::window::{at_once, headless_seconds, own_path, span_minutes};
use super::{actor, block_of, capped, counted, own_minutes, run_minutes, Ix, Ledger, World};

// A UTC day, by which a window is cut.
// PROCESS: NONE
const DAY_S: f64 = 86_400.0;

// An actor's lines, and what is open where the last day ended.
#[derive(Default)]
pub(super) struct Walk<'e> {
    pub(super) lines: Vec<&'e Event>,
    // The calls of them that ended.
    pub(super) posted: HashSet<Word>,
    // The first line whose gap to the next is not yet cut into segments.
    pub(super) next: usize,
    // Its calls begun and not ended.
    pub(super) open: Vec<&'e Event>,
    // The `Stop` it waits after.
    pub(super) between: Option<&'e Event>,
}

// Each actor's lines, and the actors in the order they first speak.
pub(super) type Walks<'e> = (HashMap<String, Walk<'e>>, Vec<String>);

pub(super) fn walks(stream: &[Event]) -> Walks<'_> {
    let mut walks: HashMap<String, Walk> = HashMap::new();
    let mut order: Vec<String> = Vec::new();
    for e in stream {
        let who = match or_s(e, "ev").as_str() {
            "PreToolUse" | "PostToolUse" | "PostToolUseFailure" => actor(e),
            "Stop" | "UserPromptSubmit" => format!("s:{}", or_s(e, "sid")),
            "SubagentStart" | "SubagentStop" => or_s(e, "aid"),
            _ => continue,
        };
        if !walks.contains_key(&who) {
            order.push(who.clone());
        }
        let walk = walks.entry(who).or_default();
        if is(e, "ev", "PostToolUse") || is(e, "ev", "PostToolUseFailure") {
            walk.posted.insert(e.word("id"));
        }
        walk.lines.push(e);
    }
    for w in walks.values_mut() {
        w.lines.shrink_to_fit();
    }
    (walks, order)
}

// The pieces of the window `(lo, hi)`: cut at each UTC midnight inside it and at `from`, where that is inside it.
fn cuts((lo, hi): (f64, f64), from: f64) -> Vec<(f64, f64)> {
    let mut at = vec![lo];
    let mut midnight = (lo / DAY_S).floor().mul_add(DAY_S, DAY_S);
    while midnight < hi {
        at.push(midnight);
        midnight += DAY_S;
    }
    if lo < from && from < hi {
        at.push(from);
    }
    at.push(hi);
    at.sort_by(f64::total_cmp);
    at.dedup();
    if at.len() < 2 {
        return vec![(lo, hi)];
    }
    at.windows(2).map(|w| (w[0], w[1])).collect()
}

// The time of a piece of the window, or of several added.
#[derive(Default)]
struct Part {
    l: Ledger,
    // The seconds of each builder that runs as a session of its own, by its actor.
    headless: HashMap<String, f64>,
}

impl Part {
    fn add(&mut self, o: &Part) {
        self.l.add_time(&o.l);
        for (who, secs) in &o.headless {
            *self.headless.entry(who.clone()).or_default() += secs;
        }
    }

    // The ledger over `window`, whose time this is: what is counted, once.
    fn whole(mut self, ix: &Ix, window: (f64, f64)) -> Ledger {
        counted(ix, window, &self.headless, &mut self.l);
        self.l
    }
}

// The time of the piece `at`, its actors' segments held in `ix` until the next piece's.
fn part(ix: &mut Ix, order: &[String], paged: &HashSet<String>, at: (f64, f64)) -> Part {
    let mut p = Part::default();
    let ix = &*ix;
    run_minutes(ix, paged, at, &mut p.l);
    own_minutes(ix, (order, paged), at, &mut p.l);
    span_minutes(ix, at, &mut p.l);
    p.headless = headless_seconds(ix, at);
    p.l.at_once = at_once(ix, order, paged, at);
    (p.l.own, p.l.stopped) = own_path(ix, order, at);
    block_of(ix, (order, paged), at, &mut p.l);
    p
}

// Books the time of `w` from `from` to its end, and all of it, in one walk.
//
// # Errors
//
// A line has no time that can be read.
pub fn book_from(w: &World, from: f64) -> Result<(Ledger, Ledger), Raised> {
    booked(w, from, &cuts(w.window, from))
}

fn booked(w: &World, from: f64, pieces: &[(f64, f64)]) -> Result<(Ledger, Ledger), Raised> {
    let (mut ix, caps) = (Ix::new(w), capped::windows(w.stream)?);
    let (mut walks, order) = walks(w.stream);
    // A page session is a detached `claude` session and logs like a main one. Its phases are its minutes, and its turns are nobody's
    // clock.
    let paged: HashSet<String> = w.pages.iter().map(|p| format!("s:{}", p.sid)).collect();
    let (mut before, mut inside) = (Part::default(), Part::default());
    for at in pieces {
        for who in &order {
            let Some(walk) = walks.get_mut(who) else {
                continue;
            };
            let made = ix.segments(who, walk, at.1, !who.starts_with("s:"))?;
            let mut made = capped::split(made, who, &caps);
            let held = ix.segs.entry(who.clone()).or_default();
            // what the last piece held and this one still needs: a segment that runs on past the cut
            held.retain(|s| s.t1 > at.0);
            held.append(&mut made);
            // a list grown by doubling holds up to twice its length
            held.shrink_to_fit();
        }
        let p = part(&mut ix, &order, &paged, *at);
        if at.0 >= from {
            inside.add(&p);
        } else {
            before.add(&p);
        }
    }
    before.add(&inside);
    let (lo, hi) = w.window;
    Ok((
        inside.whole(&ix, (from.max(lo), hi)),
        before.whole(&ix, (lo, hi)),
    ))
}

#[cfg(test)]
#[path = "days_tests.rs"]
mod tests;
