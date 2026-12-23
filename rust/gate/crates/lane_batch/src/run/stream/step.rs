// What the lane does beside an attempt's running gate ([`super`]), as a loop of [`crate::run::seam`]: the reader's [`Desc`], the
// decider [`next`] and the actor [`super::act`]. Every outcome is stamped with the second of a clock that starts at 0 with the
// watch. The list alone therefore decides when a reading, a held wake or a look at main is due, and a test paces a gate on numbers
// and waits for nothing.
//
// The gate is waited on until the next thing is due ([`Do::Watch`], which first asks the gate whether it ended). Then, each where
// it is due, main is read, the held wake is said and the attempt is read. At the gate's end the attempt is read once more where
// its fix-up is owed, and whatever is held is said. A gate that main overtook is stopped, and what is held is said, but the
// attempt is read no more.

use crate::attribute::{self, phases, Change, Red, Verdict};
use crate::run::seam::Action;

// A later reading's words for a red read while the gate runs.
pub const RUNNING: &str = "its gate still running";
// Its words for a red read at the gate's end.
pub const AT_END: &str = "read at its gate's end";

// What the reader reads before the gate is waited on: the seconds between two readings, those that a wake is held, and those
// between two looks at main (infinite where none is taken); and whether the attempt is read at all, which it is not under a
// halving, nor where the batch's one fix-up was asked for before it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Desc {
    pub every: f64,
    pub hold: f64,
    pub main: f64,
    pub reads: bool,
}

// A wake that is held: the reds added to repair `repair` since its last wake, and `how` the last of them came.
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
    // main fetched and read
    Main,
    // the gate stopped
    Stop,
    // the held wake said
    Say(Held),
    // the attempt read for the first red one pass fixes, its fix-up owed
    Early,
    // the attempt read for the reds that its fix-up's repair lacks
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
                // a wake's line that the lane could not write stops the reading, never the gate. Its reds are in the repair
                // already, and only the wake is lost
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

    // The seconds at which main, the held wake and the attempt are next due, each infinite where it never is.
    fn due(&self, d: &Desc) -> [f64; 3] {
        let read = if self.reading == Reading::Done {
            f64::INFINITY
        } else {
            self.read + d.every
        };
        let say = self.since.map_or(f64::INFINITY, |t| t + d.hold);
        [self.main + d.main, say, read]
    }

    // The first thing due now, in the order of [`Self::due`] from its `from`th on; where none is due, the gate waited on until the
    // next is.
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

    // The gate is over: what is held is said, and then the watch ends.
    fn rest(&self) -> Action<Do, ()> {
        if self.held.units.is_empty() {
            Action::End(())
        } else {
            Action::Do(Do::Say(self.held.clone()))
        }
    }
}

// The next call after `outs`, or the watch's end.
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
        // the gate is asked whether it ended before anything is done again
        _ => Action::Do(n.then(d, 3)),
    }
}

// Whether `r` is a red that the fix-up is owed for while the gate runs ([`super`]), read against `changes`.
fn owes(r: &Red, changes: &[Change]) -> bool {
    r.one_pass()
        && !r.is_row()
        && !r.rides()
        && attribute::attribute(std::slice::from_ref(r), changes) != Verdict::Unplaced
}

// The units that the fix-up is owed for at the reading `reds`, followed by the units `also`, a red tier review's; none where no
// red owes it.
pub fn owing(reds: &[Red], changes: &[Change], also: &[String]) -> Vec<String> {
    let own = reds.iter().filter(|r| owes(r, changes));
    let own: Vec<String> = own.map(|r| r.unit.clone()).collect();
    if own.is_empty() {
        return own;
    }
    own.into_iter().chain(also.iter().cloned()).collect()
}

// The units that a later reading adds to the fix-up's repair. Every red of `reds` that one pass fixes is added, placed or not, an
// owed guard message among them, since the fix-up answers each wherever the record places it. A first-pass row is not: its unit is
// cut short, only the brief at the asking can give its whole text, and the attempt's end routes it to the fix-up already
// (`read_refusal`).
//
// Two kinds that ask for no fix-up by themselves are added too: each red hook suite of the attempt's `output`, by its kept log,
// and each phase that the gate says failed with no red named. A builder briefed without them would not know that its list is
// short.
pub fn joining(reds: &[Red], output: &str) -> Vec<String> {
    let joins = reds.iter().filter(|r| r.one_pass() && !r.is_row());
    joins
        .map(|r| r.unit.clone())
        .chain(phases::suites(output))
        .chain(phases::unread(output, reds))
        .collect()
}

// Whether main, which holds `held` of them, holds every one of `commits`; false for an empty set.
pub fn takes_all(commits: &[String], held: &std::collections::BTreeSet<String>) -> bool {
    !commits.is_empty() && commits.iter().all(|c| held.contains(c))
}

#[cfg(test)]
mod tests;
