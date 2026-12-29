// The chain's `[blocking]` hand-ins, each applied to the prefixes that lack it (`red.rs`'s doc, step 2a), and what each was built on.
//
// A cure's tree held commits of the chain before it. A prefix that lacks one of them runs the cure without the code it was written on,
// so that run may be red for the absence alone. Such a prefix is asked again without its cures before it is read as red ([`rootless`]).
//
// Without them it may be red again for another reason, the red the cure mends, and then neither red is a change's of the prefix. Two
// things tell it from a change red by itself, which is red both times in the same case: the failing cases of the two runs ([`apart`]),
// and the shortest prefix that holds the base of every cure it lacks ([`rooted`]), which has neither of the two reds.
//
// What a cure was built on is every commit its base held (`lane_log::built`), needed by it or not. So a
// cure is not left out of a prefix for lacking one of them: that would leave it out of nearly every prefix, and the red it cures would
// then be charged to the chain's first change. A cure whose line names nothing is taken to need nothing.

use std::path::Path;

use karo_lane::lane_log::built::{self, bases::Bases, built_on};
use karo_lane::lane_log::names;
use serde_json::Value;

use super::{ejectable, named, Snap};
use crate::attribute::{cases, Case};
use crate::log;

// A `[blocking]` hand-in: its chain index and commit, and the length of the shortest prefix that holds all it was built on.
pub(super) struct Cure {
    pub at: usize,
    pub commit: String,
    pub base: usize,
}

// The chain's `[blocking]` hand-ins that a prefix lacking one runs with, oldest first. What each was built on is read from the logs under
// `common`, a base named by its commit asked which of the chain it holds.
//
// # Errors
//
// A base git could not read.
pub(super) fn of(
    common: &Path,
    snap: &Snap,
    lane: &[Value],
    hand_ins: &[log::HandIn],
) -> Result<Vec<Cure>, String> {
    let (pool, apart) = (log::pool(common), built::rows(common));
    let found: Vec<(usize, String)> =
        crate::snapshot::direct::blocking(snap.tree, snap.s, snap.chain, hand_ins)
            .into_iter()
            .filter_map(|(_, commit)| {
                let at = snap.chain.iter().position(|x| *x == commit)?;
                ejectable(snap.tree, &commit, lane).then_some((at, commit))
            })
            .collect();
    let named: Vec<String> = found.iter().map(|(_, c)| c.clone()).collect();
    let asked: Vec<&str> = snap.chain.iter().map(String::as_str).collect();
    let bases = Bases::read(common, &pool, &named, &asked)?;
    Ok(found
        .into_iter()
        .map(|(at, commit)| Cure {
            at,
            base: base(snap.chain, &built_on(&pool, &apart, &bases, &commit)),
            commit,
        })
        .collect())
}

// The length of the shortest prefix of `chain` that holds each of the commits `on` the chain has.
fn base(chain: &[String], on: &[&str]) -> usize {
    let last = chain.iter().rposition(|c| on.iter().any(|x| names(c, x)));
    last.map_or(0, |i| i + 1)
}

// The cures the prefix of length `k` lacks: those after its last commit.
pub(super) fn lacking(cures: &[Cure], k: usize) -> Vec<&Cure> {
    cures.iter().filter(|c| c.at >= k).collect()
}

// Whether a cure the prefix of length `k` lacks was built on a commit it lacks too.
pub(super) fn rootless(cures: &[Cure], k: usize) -> bool {
    rooted(cures, k) > k
}

// The length of the shortest prefix that holds all that the cures the prefix of length `k` lacks were built on; `k` or less where
// that prefix holds it already.
pub(super) fn rooted(cures: &[Cure], k: usize) -> usize {
    let bases = lacking(cures, k).into_iter().map(|c| c.base);
    bases.max().unwrap_or(0)
}

// Whether two runs of one prefix, their outputs `cured` (with its cures) and `alone` (without), are red in the unit `unit` for two
// reasons: each names a failing case of it, and they share none. A test and a suite's case are known by their names. A check's
// finding is known by its file alone, since a cure that edits the file moves the finding's line.
pub(super) fn apart(cured: &str, alone: &str, unit: &str) -> bool {
    let of =
        |text: &str| -> Vec<Case> { cases(text).into_iter().filter(|c| c.is_of(unit)).collect() };
    let (with, without) = (of(cured), of(alone));
    let same = |a: &Case, b: &Case| {
        let by_name = named::is_suite(unit) || (a.is_test() && b.is_test());
        !by_name || a.name() == b.name()
    };
    !with.is_empty()
        && !without.is_empty()
        && !with.iter().any(|a| without.iter().any(|b| same(a, b)))
}

#[cfg(test)]
mod tests;
