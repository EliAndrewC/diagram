// The booking, cut at each day's end. A window is booked a UTC day at a time ([`cuts`]): a day's segments are made, booked and let go
// before the next day's, so what a long window holds of them is a day's. The days add up to the window's own booking ([`Part::add`]).
//
// What is open at a day's end is carried over it ([`Walk`]): an actor's calls not yet ended, the `Stop` it waits after, and a segment
// that runs on into the next day, booked in each day for its part there.
//
// The lines are read a day at a time too ([`read_to`]), so that of a window whose lines are in a file no more than a day's are held. What a
// day needs of later ones, which calls ended and each actor's next line, is read in one pass before the first ([`walks`]).
//
// A count is no time and does not add up: a run over midnight is one run, and a builder of two days one builder. So a part holds
// seconds alone, and what is counted is counted once over the whole window it is asked for ([`Part::whole`]).

use std::borrow::Cow;
use std::collections::{HashMap, HashSet, VecDeque};
use std::iter::Peekable;

use super::super::super::events::{is, or_s, t_of, Event, Lines, Raised, Word};
use super::window::{at_once, headless_seconds, own_path, span_minutes};
use super::{actor, block_of, capped, counted, own_minutes, run_minutes, Ix, Ledger, World};

// A UTC day, by which a window is cut.
// PROCESS: NONE
const DAY_S: f64 = 86_400.0;

// An actor's lines of the piece being booked, and what is open where the last piece ended.
#[derive(Default)]
pub(super) struct Walk {
    // Its lines before the piece's end that are not yet cut into segments, in time order, and the first after them, where it has one.
    pub(super) lines: Vec<Event>,
    // Its calls that ended, over the whole window.
    pub(super) posted: HashSet<Word>,
    // Its calls begun and not ended.
    pub(super) open: Vec<Event>,
    // The `Stop` it waits after.
    pub(super) between: Option<Event>,
    // Its first line at or after each piece's end, where it has one before the next piece's: a gap over a cut ends at it.
    firsts: VecDeque<Event>,
    // The piece its last line read is in.
    piece: usize,
}

// Each actor's lines, and the actors in the order they first speak.
type Walks = (HashMap<String, Walk>, Vec<String>);

// Whose line `e` is, none of a line that is no actor's.
fn whose(e: &Event) -> Option<String> {
    Some(match or_s(e, "ev").as_str() {
        "PreToolUse" | "PostToolUse" | "PostToolUseFailure" => actor(e),
        "Stop" | "UserPromptSubmit" => format!("s:{}", or_s(e, "sid")),
        "SubagentStart" | "SubagentStop" => or_s(e, "aid"),
        _ => return None,
    })
}

// What must be known of every actor's lines before the first of `pieces` is booked, their lines themselves not held.
fn walks(stream: Lines, pieces: &[(f64, f64)]) -> Result<Walks, Raised> {
    let mut walks: HashMap<String, Walk> = HashMap::new();
    let mut order: Vec<String> = Vec::new();
    let mut piece = 0;
    for e in stream.each() {
        let Some(who) = whose(&e) else { continue };
        let t = t_of(&e)?;
        while pieces.get(piece).is_some_and(|p| p.1 <= t) {
            piece += 1;
        }
        if !walks.contains_key(&who) {
            order.push(who.clone());
        }
        let walk = walks.entry(who).or_default();
        if is(&e, "ev", "PostToolUse") || is(&e, "ev", "PostToolUseFailure") {
            walk.posted.insert(e.word("id"));
        }
        if walk.piece < piece {
            walk.piece = piece;
            walk.firsts.push_back(e.into_owned());
        }
    }
    Ok((walks, order))
}

// The lines of `rest` before `end`, each given to its actor, and after them the actor's next line, which its last gap runs to.
fn read_to<'e>(
    walks: &mut HashMap<String, Walk>,
    rest: &mut Peekable<impl Iterator<Item = Cow<'e, Event>>>,
    end: f64,
) -> Result<(), Raised> {
    while let Some(e) = rest.next_if(|e| t_of(e).is_ok_and(|t| t < end)) {
        if let Some(walk) = whose(&e).and_then(|who| walks.get_mut(&who)) {
            walk.lines.push(e.into_owned());
        }
    }
    for walk in walks.values_mut() {
        while let Some(first) = walk.firsts.front() {
            if t_of(first)? >= end {
                walk.lines.push(first.clone());
                break;
            }
            walk.firsts.pop_front();
        }
    }
    Ok(())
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
    let (mut walks, order) = walks(w.stream, pieces)?;
    let mut rest = w.stream.each().peekable();
    // A page session is a detached `claude` session and logs like a main one. Its phases are its minutes, and its turns are nobody's
    // clock.
    let paged: HashSet<String> = w.pages.iter().map(|p| format!("s:{}", p.sid)).collect();
    let (mut before, mut inside) = (Part::default(), Part::default());
    for at in pieces {
        read_to(&mut walks, &mut rest, at.1)?;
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
