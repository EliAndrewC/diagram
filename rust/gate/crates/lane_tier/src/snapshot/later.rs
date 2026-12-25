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
//
// The way back, from a mend to the red changes it is fixed on top of ([`Logs::under`]), is read by the bisection alone.

use std::collections::{BTreeSet, VecDeque};
use std::path::Path;

use l7r_gate_land_base::branches::STAGING;
use l7r_lane::lane_log::built::{bases::Bases, built_on};
use l7r_lane::lane_log::tail::Rows;
use l7r_lane::lane_log::{names, HandIn, Mentions};
use serde_json::Value;

use super::waits::{repair_of, revert_of};
use crate::log;

// What each change of a chain was built on, and those of all of them ejected since.
type Built<'b> = (Vec<Vec<&'b str>>, BTreeSet<&'b str>);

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

    // The red changes that the hand-in at index `at` of `chain` is fixed on top of, oldest first, each with its index: those before it
    // that it mends ([`Self::mends`]) and that were never reverted, and the same of each of those in its turn. One a revert took out is
    // not named, since its work is in no later tree, but what it was fixed on top of is.
    pub fn under(&self, chain: &[String], at: usize) -> Vec<(usize, String)> {
        let mut found = BTreeSet::new();
        let mut todo = vec![at];
        while let Some(j) = todo.pop() {
            for i in self.mends(chain, j) {
                if found.insert(i) {
                    todo.push(i);
                }
            }
        }
        found
            .into_iter()
            .map(|i| (i, chain[i].clone()))
            .filter(|(_, x)| revert_of(self.lane, x).is_none())
            .collect()
    }

    // The ejected changes of `chain` before index `at` that the hand-in there mends: those whose ejection filed the repair it answers. One
    // that answers no repair mends those it shares a task with, but not one another hand-in answers, which may still be red without that
    // other.
    fn mends(&self, chain: &[String], at: usize) -> Vec<usize> {
        let answers: Vec<&str> = self
            .pool
            .iter()
            .filter(|l| l["event"] == "done")
            .filter(|l| l["commit"].as_str().is_some_and(|c| names(&chain[at], c)))
            .filter_map(|l| l["repair_of"].as_str().filter(|r| !r.is_empty()))
            .collect();
        let hand_in = |x: &str| self.all.iter().find(|h| names(&h.commit, x));
        let own = hand_in(&chain[at]);
        let mended = |x: &str| {
            let repair = repair_of(self.lane, x);
            if !answers.is_empty() {
                return answers.contains(&repair.as_str());
            }
            let shares = own.zip(hand_in(x)).is_some_and(|(h, o)| o.shares(h));
            shares && self.answering(&repair).is_empty()
        };
        let before = chain[..at].iter().enumerate();
        before
            .filter(|(_, x)| self.index.ejected(x, self.lane) && mended(x))
            .map(|(i, _)| i)
            .collect()
    }

    // What each change of `chain` was built on, the lists set apart from the pool's log in `apart`, and those of them all ejected since,
    // each asked once. Of a base named by its commit the repository of `common` is asked what the waits read alone: the changes reverted
    // on `staging`, and their reverts.
    //
    // # Errors
    //
    // A base git could not read.
    pub fn built<'b>(
        &self,
        common: &Path,
        apart: &'b Rows,
        chain: &[String],
    ) -> Result<Built<'b>, String>
    where
        'a: 'b,
    {
        let reverts = self.lane.iter().filter(|l| l["event"] == "revert");
        let asked: BTreeSet<&'b str> = reverts
            .filter(|l| l["branch"] == STAGING)
            .flat_map(|l| {
                let with = l["with"].as_array().into_iter().flatten();
                with.chain([&l["reverted"], &l["to"]])
            })
            .filter_map(Value::as_str)
            .collect();
        let asked: Vec<&str> = asked.into_iter().collect();
        let bases = Bases::read(common, self.pool, chain, &asked)?;
        let on = |c: &String| built_on(self.pool, apart, &bases, c);
        let built: Vec<Vec<&str>> = chain.iter().map(on).collect();
        let all: BTreeSet<&str> = built.iter().flatten().copied().collect();
        let ejected = all
            .into_iter()
            .filter(|x| self.index.ejected(x, self.lane))
            .collect();
        Ok((built, ejected))
    }
}
