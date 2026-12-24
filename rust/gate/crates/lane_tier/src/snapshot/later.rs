// The later hand-ins that may repair an ejected change ([`Logs::after`]), one walk for every reader: a dependent's wait and a
// bisection's prefix (`waits.rs`), and the carry of a cut (`carry.rs`).
//
// Two kinds may repair a change: a hand-in sharing a task of its own, and one whose `done` line answers the repair its ejection filed.
// The second is needed because a tier repair is handed in under its repair's id (`main r<n>`) and no task of its own: it shares none
// with the change it repairs, and a change that was itself such a repair is no hand-in at all.
//
// A repair can be ejected in its turn, and its ejection files the next one: `main r1` mended by `main r2`. The two share nothing with
// each other, nor `main r2` with the change `main r1` mended, so the walk goes on from each ejected hand-in to those answering its own
// repair. Without this a hand-in built on the first change waits for ever with the work back on `staging`. Only the repair is
// followed there, never the ejected hand-in's tasks: a task it does not share with the first change is no repair of that change.

use std::collections::{BTreeSet, VecDeque};

use l7r_lane::lane_log::tail::Rows;
use l7r_lane::lane_log::{names, HandIn, Mentions};
use serde_json::Value;

use super::waits::{built_on, repair_of};
use crate::log;

// What one reading of a chain reads: every hand-in, the pool's log, the lane's and its index.
pub(super) struct Logs<'a> {
    all: Vec<HandIn>,
    pub pool: &'a Rows,
    pub lane: &'a [Value],
    index: Mentions,
}

// A later hand-in: its commit, and where it was ejected the repair that filed (empty where it filed none).
pub(super) struct Later<'a> {
    pub commit: &'a str,
    pub ejected: Option<String>,
}

impl<'a> Logs<'a> {
    pub fn new(pool: &'a Rows, lane: &'a [Value]) -> Self {
        Self {
            all: log::hand_ins(pool),
            pool,
            lane,
            index: Mentions::new(lane),
        }
    }

    // The commits whose `done` line answers `repair`.
    fn answering(&self, repair: &str) -> Vec<&str> {
        self.pool
            .iter()
            .filter(|l| !repair.is_empty() && l["event"] == "done" && l["repair_of"] == repair)
            .filter_map(|l| l["commit"].as_str())
            .collect()
    }

    // The later hand-ins that may repair `x`, each once, the nearest first. `keeps` is asked of a hand-in and the ejected change it
    // answers, `x` or a repair further on: one it refuses is not named, nor what repaired it.
    pub fn after<'s>(
        &'s self,
        x: &'s str,
        keeps: impl Fn(&str, &str) -> bool + 's,
    ) -> impl Iterator<Item = Later<'s>> + 's {
        let hx = self.all.iter().find(|h| names(&h.commit, x));
        let shared = self
            .all
            .iter()
            .filter(|o| hx.is_some_and(|hx| o.shares(hx)))
            .map(|o| o.commit.as_str());
        let answering = self.answering(&repair_of(self.lane, x));
        let mut todo: VecDeque<(&str, &str)> = shared.chain(answering).map(|c| (c, x)).collect();
        let mut seen = vec![x];
        std::iter::from_fn(move || {
            while let Some((commit, from)) = todo.pop_front() {
                if seen.iter().any(|s| names(commit, s)) || !keeps(commit, from) {
                    continue;
                }
                seen.push(commit);
                let gone = self.index.ejected(commit, self.lane);
                let ejected = gone.then(|| repair_of(self.lane, commit));
                if let Some(next) = &ejected {
                    todo.extend(self.answering(next).into_iter().map(|c| (c, commit)));
                }
                return Some(Later { commit, ejected });
            }
            None
        })
    }

    // What each change of `chain` was built on, and those of them all ejected since, each asked once.
    pub fn built(&self, chain: &[String]) -> (Vec<Vec<&'a str>>, BTreeSet<&'a str>) {
        let built: Vec<Vec<&str>> = chain.iter().map(|c| built_on(self.pool, c)).collect();
        let all: BTreeSet<&str> = built.iter().flatten().copied().collect();
        let ejected = all
            .into_iter()
            .filter(|x| self.index.ejected(x, self.lane))
            .collect();
        (built, ejected)
    }
}
