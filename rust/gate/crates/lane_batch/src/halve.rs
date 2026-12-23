// The halving: which set a red batch runs next where the gate's record cannot place its red, and what each result means. It works
// on the changes' indices in hand-in order and runs nothing itself; the batch's run (`run/sets.rs`) carries, gates and pushes each
// set as any attempt, and ejects what this names.
//
// The rules:
//
// - The first half of a set is its first `len / 2` changes (`[A B C]` runs `[A]`, then `[B]`), and it runs as a batch of its own. A
//   green half is pushed at once, since it was gated exactly as it lands.
// - A red half is halved again, its second half waiting on the first's run. Where the first is green, the second is red without a
//   run of its own, because its parent was red on the main the first now lands on, and it is halved in turn. Where the first is
//   red, the second is untested, and runs.
// - A change left alone in a set known red by inference is ejected without a run (`why` `inferred`), once every other change has
//   landed or been ejected. Where two bad changes leave two such, each is ejected so, in hand-in order, at the end: the
//   algorithmically easier route.
// - A change whose own one-change run is red is ejected at once (`why` `red`), since that red is its alone. So is a one-change set
//   whose first red run was its own, a batch of one change.
// - Untested sets that stand next to each other at the front run together, as the ejected change's untested sibling and the
//   untested other half do after a `red` ejection. Run apart, they would take more runs than the ceil(log2 n) + 1 allowed for
//   finding a single bad change among n (`tests::every_single_bad_change_of_n_1_to_8_is_found_within_the_bound`).
// - A flake is not retried: a red set is run again [`LANE_RETRY`] times before it is read red, which is none. The one red that is
//   run again is the runner's, before a halving hears of it: a gate red only in hook suites that pass alone (`run/flaky.rs`).
// - A halving narrowed to the candidates that a red unit names ([`Halving::narrowed`]) halves over them alone. The batch's other
//   changes, the riders, ride with every set it runs, in hand-in order, until a run is green, which lands them. No unit named them,
//   so a set's red is read as its candidates' alone: a lone candidate that runs red beside riders is ejected `red`, though the run
//   was not its own, and the halving never ejects or pins a rider (`crate::tripwire`). A rider that was at fault after all costs
//   the candidates of its runs their ejection. That is accepted, as the record is trusted where it names one candidate; the rider
//   runs again with the rest once the halving is done, and is read afresh.
//
// Each `Ran`, `Inferred` and `Sibling` carries the run the knowledge rests on (`n`), so that an `inferred` ejection's repair names
// that attempt's file, and the tripwire's ask (`crate::tripwire::files`) gets the attempt its red rests on.

use std::collections::VecDeque;

// GUESS knob: how often a red set is run again before it is read red. None, since a flake costs one halving step, where a retry
// would cost a whole run on every true red.
pub const LANE_RETRY: usize = 0;

// What is known of a set.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Known {
    // Run as a set of its own and red, at run `n`.
    Ran(usize),
    // Red without a run of its own: its parent red at run `n`, the first half beside it green.
    Inferred(usize),
    // The second half of a set red at run `n`, waiting on the first half's run.
    Sibling(usize),
    Unknown,
}

// Why a change leaves the batch, as its `eject` line writes it.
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

// The halving's next step.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Next {
    // Run these changes as an attempt, then [`Halving::record`] its result.
    Run(Vec<usize>),
    // Eject this change, its red resting on run `at`.
    Eject { change: usize, why: Why, at: usize },
    // Every change landed or ejected.
    Done,
}

// A halving in progress.
#[derive(Debug, Clone)]
pub struct Halving {
    sets: VecDeque<(Vec<usize>, Known)>,
    // The singles known red by inference, ejected at the end.
    left: VecDeque<(usize, usize)>,
    // The changes riding with each set run until one is green (the opening comment).
    riders: Vec<usize>,
    retry: usize,
    tries: usize,
}

impl Halving {
    // The halving of `changes`, which ran together red at run `n`, with `retry` runs again of a red set.
    #[must_use]
    pub fn new(changes: Vec<usize>, n: usize, retry: usize) -> Self {
        Self::narrowed(changes, Vec::new(), n, retry)
    }

    // The halving of the `candidates` that a red unit named, the batch's `riders` riding with each set run until one is green.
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

    // The next step; a [`Next::Run`] is answered again, unchanged, until its result is recorded.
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

    // The last [`Next::Run`]'s result: green (pushed), or red at run `n` - read red only past its retries.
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
        // only a set that waited on the finished run as its sibling learns from it; any other beside it stays as it was
        if let Some((_, Known::Sibling(m))) = self.sets.get(at) {
            let m = *m;
            self.sets[at].1 = if green {
                Known::Inferred(m)
            } else {
                Known::Unknown
            };
        }
    }

    // Drops the [`Next::Run`] set with no run, every change of it having landed before it ran: its tasks were ticked on
    // `origin/main` mid-halving, or its commits were held there. Nothing is known of the set, so a sibling waiting on it is
    // untested on the main it now lands on, and runs; it is never inferred red from a run that never was. Left unrecorded, the set
    // would be answered again forever. The riders of a narrowed halving were in that set, so they landed with it and ride with no
    // later one, as after a green run.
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
