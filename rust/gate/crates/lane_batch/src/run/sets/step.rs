// The carried batch's decider: which set of the batch runs next and what each attempt's end means, as a loop of
// [`super::super::seam`] over the changes' indices in hand-in order. Each set is brought, what `origin/main` already holds is
// dropped, and the rest is carried and landed. A red that the record cannot place is halved ([`crate::halve`]), the halving's
// ejections made on the way. The batch ends once no change is left.

use super::super::seam::Action;
use crate::halve::{Halving, Next, Why, LANE_RETRY};

// How many changes the batch has, whether its fix-up is still awaited, and the runs and failed pushes that its lines already hold.
// Those count an earlier runner's too: a second failed push is the second whichever runner made the first.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Desc {
    pub changes: usize,
    pub waiting: bool,
    pub runs: usize,
    pub push_failures: usize,
}

// What the actor does, one call each.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Do {
    // a halving's ejection, its red resting on run `at`
    Eject {
        change: usize,
        why: Why,
        at: usize,
    },
    // the tree brought to `origin/main`, and which of the set main already holds read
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
pub enum Outcome {
    Ejected(Vec<usize>),
    OnMain(Vec<usize>),
    Carried(Vec<usize>),
    Landed(Came),
    Integrated,
}

// How a set's attempt came back.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Came {
    Pushed,
    // the same set runs again: after a ledger row's refusal, a gate's holder waited out, a suite that passed alone, a fix-up's own
    // red
    Again,
    PushFailed,
    // these left waiting on a hold
    Held(Vec<usize>),
    // a placed red's changes ejected, with no halving under way
    Out(Vec<usize>),
    // the changes first-pass rows name ejected, which ends a halving
    Refused(Vec<usize>),
    // the halving under way is told that its set was green or red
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
pub enum Fin {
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
    // The next set: the halving's, with its ejections made on the way, or else every change left. The end where all are landed,
    // ejected or waiting.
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

    // What `origin/main` holds of the set is landed, and is counted so once: a halving can ask again for a change already read as
    // landed beside a red sibling. A halving's set that is wholly landed before its run is told to the halving, which would
    // otherwise answer the same set again forever.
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

    // Some carries of the set may have stopped. The changes not carried leave the batch, ejected by the carry, and a halving under
    // way ends: the set it asked for no longer runs as asked, and a result recorded for the survivors would be read as the whole
    // set's. The rest run as one and a red of theirs is read afresh, the algorithmically easier route.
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
            // the push failed after a green gate, most often because main moved under it. The first time the same set runs again
            // on the tree brought to the new `origin/main`; a halving asks for the same set again, its result not recorded. The
            // second time the set is one `integrate` repair and the batch ends, with a halving's changes not yet run left waiting
            // for the next batch
            Came::PushFailed => {
                self.push_failures += 1;
                if self.push_failures >= 2 {
                    return Action::Do(Do::Integrate(self.set.clone()));
                }
            }
            // the held changes leave the batch, neither landed nor ejected, so they read `waiting` once it ends; a halving ends,
            // as at a conflict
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

// The next call after `outs`, or the run's end. The loop ends because every red ejects a change, narrows a halving, ends the batch
// or runs its set again, and the last happens once on one content of the tree (`flaky`) and once for the batch's one fix-up.
pub fn next(d: &Desc, outs: &[Outcome]) -> Action<Do, Fin> {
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
