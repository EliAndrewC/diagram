//! THE HALVING (feature 461 T24, plan D6 steps 3 and 5, its table; US4, FR-004): which set a red batch runs next where the gate's
//! record cannot place its red, and what each result means. Pure, over the changes' indices in hand-in order; `runner/run.rs` carries,
//! gates and pushes each set as any attempt, and ejects what this names.
//!
//! THE RULES, each labeled:
//! - The changes in hand-in order; the FIRST HALF is the first `len / 2` of a set (D6's table: `[A B C]` runs `[A]`, then `[B]`) and
//!   runs as a batch of its own. A green half is pushed at once (it was gated exactly as it lands, Zuul's rule). D6, literal.
//! - A red half is halved again; its second half waits on the first's run. Where the first is green, the second is red WITHOUT a run
//!   of its own (its parent was red on the main the first now lands on) and is halved in turn; where the first is red, the second is
//!   untested and runs. D6's table, literal.
//! - A change left alone in a set known red by inference is ejected without a run (`why` `inferred`) once every other change has
//!   landed or been ejected: D6's "the one left after every other change landed green", the table's `[D E F]` run before C is
//!   ejected. Where two bad changes leave two such singles (the plan is silent), each is ejected `inferred`, in hand-in order, at
//!   the end: the easier route.
//! - A change whose own one-change run is red is ejected at once (`why` `red`: that red is its alone), and so is a one-change set
//!   whose first red run was its own (a one-change batch).
//! - THE REST RUNS AS ONE: untested sets that stand next to each other at the front run together (after a `red` ejection, the
//!   ejected change's untested sibling and the untested other half). D6 step 2's "it is ejected and the rest runs again"; without it
//!   n = 4 with A bad took 4 runs and n = 6 with B bad took 5, past US4's ceil(log2 n) + 1 (counted by
//!   `tests::every_single_bad_change_of_n_1_to_8_is_found_within_the_bound`).
//! - NO RETRY OF A FLAKE: a red set is run again [`LANE_RETRY`] times before it is read red (D6 step 5).
//!   The one red run again is the runner's, before a halving hears of it: a gate red only in hook suites that pass alone (461 T125,
//!   `runner/run/flaky.rs`).
//! - THE RIDERS (461 T78, D6 step 2's "the halving runs over those candidates only, the others riding with the first half"): a
//!   halving NARROWED to the candidates a red unit names ([`Halving::narrowed`]) halves over them alone; the batch's other changes
//!   ride with every set it runs, in hand-in order, until a run is green, which lands them. They are presumed innocent of the red
//!   (no unit named them), so a set's red is read as its candidates' alone: a lone candidate run red beside riders is ejected `red`
//!   though the run was not its own, and a rider is never ejected nor pinned by the halving (`crate::tripwire`'s doc). A rider that
//!   was red after all costs the candidates of its runs their ejection, and once the halving is done it runs again with the rest,
//!   read afresh: the cost accepted, as the one-candidate path's own trust in the record.
//!
//! Each `Ran`, `Inferred` and `Sibling` carries the run the knowledge rests on (`n`): an `inferred` ejection's repair names that
//! attempt's file, so the tripwire's ask (`crate::tripwire::files`) gets the attempt its red rests on.

use std::collections::VecDeque;

/// How often a red set is run again before it is read red: none (GUESS knob, D6 step 5; Gas Town's `retry_flaky_tests` priced: a
/// flake costs one halving step, a retry a whole run on every true red).
pub const LANE_RETRY: usize = 0;

/// What is known of a set.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Known {
    /// Run as a set of its own and red, at run `n`.
    Ran(usize),
    /// Red without a run of its own: its parent red at run `n`, the first half beside it green.
    Inferred(usize),
    /// The second half of a set red at run `n`, waiting on the first half's run.
    Sibling(usize),
    Unknown,
}

/// Why a change leaves the batch, as its `eject` line writes it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Why {
    Red,
    Inferred,
}

impl Why {
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Red => "red",
            Self::Inferred => "inferred",
        }
    }
}

/// The halving's next step.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Next {
    /// Run these changes as an attempt, then [`Halving::record`] its result.
    Run(Vec<usize>),
    /// Eject this change, its red resting on run `at`.
    Eject { change: usize, why: Why, at: usize },
    /// Every change landed or ejected.
    Done,
}

/// A halving in progress (the module's doc).
#[derive(Debug, Clone)]
pub struct Halving {
    sets: VecDeque<(Vec<usize>, Known)>,
    /// The singles known red by inference, ejected at the end.
    left: VecDeque<(usize, usize)>,
    /// The changes riding with each set run until one is green (the module's doc).
    riders: Vec<usize>,
    retry: usize,
    tries: usize,
}

impl Halving {
    /// The halving of `changes`, which ran together red at run `n`, with `retry` runs again of a red set.
    #[must_use]
    pub fn new(changes: Vec<usize>, n: usize, retry: usize) -> Self {
        Self::narrowed(changes, Vec::new(), n, retry)
    }

    /// The halving of the `candidates` a red unit named, the batch's `riders` riding with each set run until one is green (461 T78).
    #[must_use]
    pub fn narrowed(candidates: Vec<usize>, riders: Vec<usize>, n: usize, retry: usize) -> Self {
        Self {
            sets: VecDeque::from([(candidates, Known::Ran(n))]),
            left: VecDeque::new(),
            riders,
            retry,
            tries: 0,
        }
    }

    /// The next step; a [`Next::Run`] is answered again, unchanged, until its result is recorded.
    pub fn advance(&mut self) -> Next {
        while let Some((set, known)) = self.sets.pop_front() {
            match known {
                Known::Unknown | Known::Sibling(_) => {
                    let mut run = set;
                    while let Some((more, Known::Unknown)) = self.sets.front() {
                        run.extend(more);
                        self.sets.pop_front();
                    }
                    self.sets.push_front((run.clone(), Known::Unknown));
                    run.extend(&self.riders);
                    run.sort_unstable();
                    return Next::Run(run);
                }
                Known::Ran(at) if set.len() == 1 => {
                    return Next::Eject {
                        change: set[0],
                        why: Why::Red,
                        at,
                    }
                }
                Known::Inferred(at) if set.len() == 1 => self.left.push_back((set[0], at)),
                Known::Ran(at) | Known::Inferred(at) => {
                    let (first, second) = set.split_at(set.len() / 2);
                    self.sets.push_front((second.to_vec(), Known::Sibling(at)));
                    self.sets.push_front((first.to_vec(), Known::Unknown));
                }
            }
        }
        self.left
            .pop_front()
            .map_or(Next::Done, |(change, at)| Next::Eject {
                change,
                why: Why::Inferred,
                at,
            })
    }

    /// The last [`Next::Run`]'s result: green (pushed), or red at run `n` - read red only past its retries.
    pub fn record(&mut self, green: bool, n: usize) {
        if !green && self.tries < self.retry {
            self.tries += 1;
            return;
        }
        self.tries = 0;
        let Some((set, _)) = self.sets.pop_front() else {
            return;
        };
        if green {
            self.riders.clear();
        } else {
            self.sets.push_front((set, Known::Ran(n)));
        }
        let at = usize::from(!green);
        // the set beside a finished run is its sibling or none (every bad subset of n = 1 to 6 driven, 2026-11-28): one test of both
        if let Some((_, Known::Sibling(m))) = self.sets.get(at) {
            let m = *m;
            self.sets[at].1 = if green {
                Known::Inferred(m)
            } else {
                Known::Unknown
            };
        }
    }

    /// The [`Next::Run`] set dropped with no run: every change of it landed before it ran (461 T79: its tasks ticked on `origin/main`
    /// mid-halving, or its commits held there), so nothing is known of it, and a sibling waiting on it is untested on the main it now
    /// lands on and runs - never inferred red from a run that never was. Unrecorded, the set was answered again forever. The riders of
    /// a narrowed halving (461 T78) rode with that set, so they landed with it and ride with no later one - as after a green run.
    pub fn landed(&mut self) {
        self.tries = 0;
        self.riders.clear();
        self.sets.pop_front();
        if let Some((_, k @ Known::Sibling(_))) = self.sets.front_mut() {
            *k = Known::Unknown;
        }
    }
}

#[cfg(test)]
mod tests;
