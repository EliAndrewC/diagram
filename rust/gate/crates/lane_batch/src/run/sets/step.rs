// THE CARRIED BATCH'S DECIDER (feature 491 T08; plan D1, D6): which set of a batch runs next and what each attempt's end means, as
// [`super::super::seam`]'s loop over the changes' indices in hand-in order. The order is `run_batch`'s as it stood inline,
// unchanged: each set brought, what `origin/main` already holds dropped, the rest carried and landed; a red the record cannot place
// halved ([`crate::halve`], 461 T24), its ejections made on the way; the batch ended once no change is left.

use super::super::seam::Action;
use crate::halve::{Halving, Next, Why, LANE_RETRY};

// THE DESCRIPTION: how many changes the batch has, its fix-up still awaited, and the runs and failed pushes its lines already hold (a
// resumed batch's earlier runner's: 461 T19's second failed push is the second whichever runner ran the first).
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub(in crate::run) struct Desc {
    pub changes: usize,
    pub waiting: bool,
    pub runs: usize,
    pub push_failures: usize,
}

// What the actor does, one call each.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(in crate::run) enum Do {
    // a halving's ejection, its red resting on run `at`
    Eject {
        change: usize,
        why: Why,
        at: usize,
    },
    // the tree brought to `origin/main`, and which of the set it holds read
    Bring(Vec<usize>),
    Carry(Vec<usize>),
    Land {
        set: Vec<usize>,
        n: usize,
        halving: bool,
    },
    // the set whose push failed twice filed as a repair
    Integrate(Vec<usize>),
}

// What each call returned.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(in crate::run) enum Outcome {
    Ejected(Vec<usize>),
    OnMain(Vec<usize>),
    Carried(Vec<usize>),
    Landed(Came),
    Integrated,
}

// How a set's attempt came back.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(in crate::run) enum Came {
    Pushed,
    // the same set again: a ledger row's refusal, a gate's holder waited out, a suite that passed alone, a fix-up's own red
    Again,
    PushFailed,
    // these left waiting on a hold
    Held(Vec<usize>),
    // a placed red's changes ejected; a halving is never under way
    Out(Vec<usize>),
    // the changes first-pass rows name ejected, which ends a halving
    Refused(Vec<usize>),
    // the halving under way told its set was green or red
    Record(bool),
    Halve {
        named: Vec<usize>,
        riders: Vec<usize>,
    },
    // the batch waits, open, for its fix-up
    Waits,
    // the batch over as it stands
    Over,
}

// How the run ends.
#[derive(Debug, PartialEq, Eq)]
pub(in crate::run) enum Fin {
    Waiting,
    Ended {
        landed: Vec<usize>,
        waited: Vec<usize>,
        runs: usize,
    },
}

// The run so far, as the outcomes tell it.
#[derive(Debug, Default)]
struct Book {
    left: Vec<usize>,
    landed: Vec<usize>,
    waited: Vec<usize>,
    halving: Option<Halving>,
    // the set asked for last, less what left it
    set: Vec<usize>,
    runs: usize,
    push_failures: usize,
}

impl Book {
    // The next set: the halving's (its ejections made on the way), else every change left; none once all are landed or ejected.
    fn ask(&mut self) -> Action<Do, Fin> {
        match self.halving.as_mut().map(Halving::advance) {
            Some(Next::Run(set)) => return self.bring(set),
            Some(Next::Eject { change, why, at }) => {
                return Action::Do(Do::Eject { change, why, at })
            }
            Some(Next::Done) | None => self.halving = None,
        }
        if self.left.is_empty() {
            return self.end();
        }
        self.bring(self.left.clone())
    }

    fn bring(&mut self, set: Vec<usize>) -> Action<Do, Fin> {
        self.set.clone_from(&set);
        Action::Do(Do::Bring(set))
    }

    fn end(&self) -> Action<Do, Fin> {
        Action::End(Fin::Ended {
            landed: self.landed.clone(),
            waited: self.waited.clone(),
            runs: self.runs,
        })
    }

    fn out(&mut self, gone: &[usize]) {
        self.left.retain(|i| !gone.contains(i));
    }

    fn tell(&mut self, o: &Outcome) -> Action<Do, Fin> {
        match o {
            Outcome::Ejected(gone) => {
                self.out(gone);
                self.ask()
            }
            Outcome::OnMain(held) => self.on_main(held),
            Outcome::Carried(on) => self.carried(on),
            Outcome::Landed(came) => self.came(came),
            Outcome::Integrated => self.end(),
        }
    }

    // What `origin/main` holds of the set is landed, read so ONCE: a halving asks again for a change read landed beside a red sibling
    // (repair r11 of 461 T77/T79). A halving's set wholly landed before its run is told so (461 T79), or the halving answers the same
    // set again forever (repair r5: batch 461-4's coverage run hung 4 h 32 min on it).
    fn on_main(&mut self, held: &[usize]) -> Action<Do, Fin> {
        let (landed, set) = (&self.landed, &self.set);
        let fresh = |i: &&usize| held.contains(i) && !landed.contains(i);
        let fresh: Vec<usize> = set.iter().filter(fresh).copied().collect();
        self.landed.extend(fresh);
        self.out(held);
        self.set.retain(|i| !held.contains(i));
        if !self.set.is_empty() {
            return Action::Do(Do::Carry(self.set.clone()));
        }
        if let Some(h) = self.halving.as_mut() {
            h.landed();
        }
        self.ask()
    }

    // A set some of whose carries stopped (461 T25): those not carried leave the batch, ejected by the carry, and a halving under way
    // ends - the set it asked for no longer runs as asked, and a result recorded for the survivors would be read as the whole set's -
    // so the rest run as one, a red of theirs read afresh (the easier route).
    fn carried(&mut self, on: &[usize]) -> Action<Do, Fin> {
        if on.len() < self.set.len() {
            let gone = |i: &&usize| !on.contains(i);
            let gone: Vec<usize> = self.set.iter().filter(gone).copied().collect();
            self.out(&gone);
            self.halving = None;
        }
        self.set = on.to_vec();
        if self.set.is_empty() {
            return self.ask();
        }
        self.runs += 1;
        Action::Do(Do::Land {
            set: self.set.clone(),
            n: self.runs,
            halving: self.halving.is_some(),
        })
    }

    fn record(&mut self, green: bool) {
        if let Some(h) = self.halving.as_mut() {
            h.record(green, self.runs);
        }
    }

    fn came(&mut self, came: &Came) -> Action<Do, Fin> {
        match came {
            Came::Pushed => {
                let set = self.set.clone();
                self.out(&set);
                self.landed.extend(set);
                self.record(true);
            }
            Came::Again => {}
            // THE PUSH FAILED AFTER A GREEN GATE (461 T19; plan, Risks, "Two writers of main"): the first time, the same set runs again
            // on the tree brought to the new `origin/main` (a halving asks the same set again, its result not recorded); the second,
            // the set is one `integrate` repair and the batch ends, a halving's changes not yet run left `waiting` for the next batch
            Came::PushFailed => {
                self.push_failures += 1;
                if self.push_failures >= 2 {
                    return Action::Do(Do::Integrate(self.set.clone()));
                }
            }
            // the held leave the batch, neither landed nor ejected (461 T109), so they read `waiting` once it ends; a halving ends, as
            // at a conflict
            Came::Held(waited) => {
                self.out(waited);
                self.waited.extend(waited);
                self.halving = None;
            }
            Came::Out(gone) => self.out(gone),
            Came::Refused(gone) => {
                self.out(gone);
                self.halving = None;
            }
            Came::Record(green) => self.record(*green),
            Came::Halve { named, riders } => {
                let (named, riders) = (named.clone(), riders.clone());
                self.halving = Some(Halving::narrowed(named, riders, self.runs, LANE_RETRY));
            }
            Came::Waits => return Action::End(Fin::Waiting),
            Came::Over => return self.end(),
        }
        self.ask()
    }
}

// THE DECIDER: the next call after `outs`, or the run's end. Every red ejects a change, narrows a halving or - once on one content of
// the tree - runs its set again (`flaky`, 461 T125), so the loop ends.
pub(in crate::run) fn next(d: &Desc, outs: &[Outcome]) -> Action<Do, Fin> {
    if d.waiting {
        return Action::End(Fin::Waiting);
    }
    let mut book = Book {
        left: (0..d.changes).collect(),
        runs: d.runs,
        push_failures: d.push_failures,
        ..Book::default()
    };
    let first = book.ask();
    outs.iter().fold(first, |_, o| book.tell(o))
}

#[cfg(test)]
mod tests;
