// THE RUNNING GATE'S READING BEHIND THE SEAM (feature 491 T07; plan D1, D6, `plan/m1-runner-run.md`'s "The order inside it"): what the
// lane does beside an attempt's running `make` ([`super`]'s doc), as [`crate::run::seam`]'s loop - the reader's [`Desc`], the decider
// [`next`], the actor [`super::act`]. Every outcome is stamped in seconds of a clock the watch starts at 0, so when a reading, a
// held wake or a look at main is due is decided from the list alone, and a test paces a gate on numbers, waiting for nothing.
//
// The order is the one the loop had inline, unchanged: the gate waited on until the next thing is due ([`Do::Watch`], which asks the
// gate first whether it ended); then, each where it is due, main read, the held wake said, the attempt read. At the gate's end the
// attempt is read once more where its fix-up is owed (468 T20) and whatever is held is said (468 T37); a gate main overtook is
// stopped and what is held said, the attempt read no more (468 T166).

use crate::attribute::{self, phases, Change, Red, Verdict};
use crate::run::seam::Action;

// A later reading's words for a red read while the gate runs.
pub const RUNNING: &str = "its gate still running";
// Its words for a red read at the gate's end.
pub const AT_END: &str = "read at its gate's end";

// THE DESCRIPTION the reader reads before the gate is waited on: the seconds between two readings, those a wake is held, those
// between two looks at main (infinite where none is taken), and whether the attempt is read at all - not under a halving, nor once
// the batch's one fix-up was asked before it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Desc {
    pub every: f64,
    pub hold: f64,
    pub main: f64,
    pub reads: bool,
}

// THE WAKE HELD (468 T37): the reds appended to repair `repair` since its last wake, and `how` the last of them came.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Held {
    pub repair: String,
    pub units: Vec<String>,
    pub how: &'static str,
}

// What the actor does, one call each.
#[derive(Debug, Clone, PartialEq)]
pub enum Do {
    // the gate waited on until its end or this second of the clock, whichever comes first
    Watch(f64),
    // main fetched and read (468 T166)
    Main,
    // the gate stopped
    Stop,
    // the held wake said
    Say(Held),
    // the attempt read for the first red one pass fixes, its fix-up owed
    Early,
    // the attempt read for the reds its fix-up's repair lacks (468 T20)
    Later,
}

// What each call returned.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum What {
    // the gate ended, or the second waited for came with it still running
    Ended,
    Due,
    // whether main holds the batch's every change
    Main(bool),
    Stopped,
    // whether the wake's line was written
    Said(bool),
    // whether the reading owed the fix-up
    Owed(bool),
    // the repair and the reds added to it
    Added(String, Vec<String>),
    // a reading whose line could not be written
    Failed,
}

// An outcome, stamped with the clock's second at which its call returned.
#[derive(Debug, Clone, PartialEq)]
pub struct Outcome {
    pub at: f64,
    pub what: What,
}

// Where the reading of the running attempt stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Reading {
    // No fix-up owed yet: each reading asks for the first red.
    Watching,
    // This attempt's fix-up owed: each reading, and one more at the gate's end, appends its later reds.
    Appending,
    // Nothing more to read: a halving, a fix-up spent before this attempt, or a line the lane could not write.
    Done,
}

// What the outcomes so far come to. A call began when the one before it returned, so `read` and `main` are when the last reading
// and the last look at main BEGAN, and `held` is from when its last red was added.
struct Now {
    at: f64,
    read: f64,
    main: f64,
    reading: Reading,
    held: Held,
    since: Option<f64>,
    // the gate has ended, or was stopped
    over: bool,
}

impl Now {
    fn of(d: &Desc, outs: &[Outcome]) -> Self {
        let reading = if d.reads {
            Reading::Watching
        } else {
            Reading::Done
        };
        let mut n = Self {
            at: 0.0,
            read: 0.0,
            main: 0.0,
            reading,
            held: Held::default(),
            since: None,
            over: false,
        };
        for o in outs {
            n.take(o);
        }
        n
    }

    fn take(&mut self, o: &Outcome) {
        let began = std::mem::replace(&mut self.at, o.at);
        match &o.what {
            What::Due => {}
            What::Ended | What::Stopped => self.over = true,
            What::Main(_) => self.main = began,
            What::Said(ok) => {
                self.held = Held::default();
                self.since = None;
                // a line the lane could not write stops the reading, never the gate: the attempt's end asks as before
                if !ok {
                    self.reading = Reading::Done;
                }
            }
            What::Owed(owed) => {
                self.read = began;
                if *owed {
                    self.reading = Reading::Appending;
                }
            }
            What::Added(repair, units) => {
                self.read = began;
                self.add(repair, units);
            }
            What::Failed => {
                self.read = began;
                self.reading = Reading::Done;
            }
        }
    }

    // `units` added to repair `repair`, held from now.
    fn add(&mut self, repair: &str, units: &[String]) {
        if units.is_empty() {
            return;
        }
        repair.clone_into(&mut self.held.repair);
        self.held.units.extend_from_slice(units);
        self.held.how = if self.over { AT_END } else { RUNNING };
        self.since = Some(self.at);
    }

    // The seconds at which main, the held wake and the attempt are next due, infinite where one never is.
    fn due(&self, d: &Desc) -> [f64; 3] {
        let read = if self.reading == Reading::Done {
            f64::INFINITY
        } else {
            self.read + d.every
        };
        let say = self.since.map_or(f64::INFINITY, |t| t + d.hold);
        [self.main + d.main, say, read]
    }

    // The first thing due now from the `from`th of [`Self::due`] on, in its order; none, the gate waited on until the next.
    fn then(&self, d: &Desc, from: usize) -> Do {
        let due = self.due(d);
        match (from..due.len()).find(|i| self.at >= due[*i]) {
            Some(0) => Do::Main,
            Some(1) => Do::Say(self.held.clone()),
            Some(_) if self.reading == Reading::Watching => Do::Early,
            Some(_) => Do::Later,
            None => Do::Watch(due.into_iter().fold(f64::INFINITY, f64::min)),
        }
    }

    // The gate over: what is held said, then the watch's end.
    fn rest(&self) -> Action<Do, ()> {
        if self.held.units.is_empty() {
            Action::End(())
        } else {
            Action::Do(Do::Say(self.held.clone()))
        }
    }
}

// THE DECIDER: the next call after `outs`, or the watch's end (the module's doc).
pub fn next(d: &Desc, outs: &[Outcome]) -> Action<Do, ()> {
    let n = Now::of(d, outs);
    let last = outs.last().map(|o| &o.what);
    match last {
        Some(What::Ended) if n.reading == Reading::Appending => Action::Do(Do::Later),
        Some(What::Main(true)) => Action::Do(Do::Stop),
        _ if n.over => n.rest(),
        Some(What::Due) => Action::Do(n.then(d, 0)),
        Some(What::Main(false)) => Action::Do(n.then(d, 1)),
        Some(What::Said(_)) => Action::Do(n.then(d, 2)),
        // the gate asked whether it ended before anything is done again
        _ => Action::Do(n.then(d, 3)),
    }
}

// Whether `r` is a red the fix-up is owed for while the gate runs ([`super`]'s doc), read against `changes`.
fn owes(r: &Red, changes: &[Change]) -> bool {
    r.one_pass()
        && !r.is_row()
        && !r.rides()
        && attribute::attribute(std::slice::from_ref(r), changes) != Verdict::Unplaced
}

// The units the fix-up is owed for at the reading `reds`, the units `also` (a red tier review's, 468 T25) after them; none where no
// red owes it.
pub fn owing(reds: &[Red], changes: &[Change], also: &[String]) -> Vec<String> {
    let own = reds.iter().filter(|r| owes(r, changes));
    let own: Vec<String> = own.map(|r| r.unit.clone()).collect();
    if own.is_empty() {
        return own;
    }
    own.into_iter().chain(also.iter().cloned()).collect()
}

// The units of `reds` a later reading adds to the fix-up's repair: every red one pass fixes, placed or not, an owed guard message
// too, since the fix-up answers each wherever the record places it (`fixup::owed`'s doc) - never a first-pass row: its whole text,
// which its unit cuts, is the brief's only at the asking (462 T627), and the attempt's end routes it to the fix-up already
// (`read_refusal`). And, though neither asks a fix-up by itself (501 T77): each red hook suite of the attempt's `output`, by its kept
// log, and each phase the gate says failed with no red named - lane-648's fix-up was briefed on lint and coverage alone, its five red
// suites in no list it could read.
pub fn joining(reds: &[Red], output: &str) -> Vec<String> {
    let joins = reds.iter().filter(|r| r.one_pass() && !r.is_row());
    joins
        .map(|r| r.unit.clone())
        .chain(phases::suites(output))
        .chain(phases::unread(output, reds))
        .collect()
}

// Whether main, holding `held` of them, holds every one of `commits`; none of an empty set.
pub fn takes_all(commits: &[String], held: &std::collections::BTreeSet<String>) -> bool {
    !commits.is_empty() && commits.iter().all(|c| held.contains(c))
}

#[cfg(test)]
mod tests;
