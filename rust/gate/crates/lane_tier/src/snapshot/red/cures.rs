// The chain's `[blocking]` hand-ins, each applied to the prefixes that lack it (`red.rs`'s doc, step 2a), and what each was built on.
//
// A cure's tree held commits of the chain before it. A prefix that lacks one of them runs the cure without the code it was written on,
// so that run may be red for the absence alone. Such a prefix is asked again without its cures before it is read as red ([`rootless`]).
//
// What a cure was built on is its `built_on` (`lane_log::built`), every commit its base held that main lacked, needed by it or not. So a
// cure is not left out of a prefix for lacking one of them: that would leave it out of nearly every prefix, and the red it cures would
// then be charged to the chain's first change. A cure whose line names nothing is taken to need nothing.

use std::path::Path;

use l7r_lane::lane_log::built::{self, built_on};
use l7r_lane::lane_log::names;
use serde_json::Value;

use super::{ejectable, Snap};
use crate::log;

// A `[blocking]` hand-in: its chain index and commit, and the length of the shortest prefix that holds all it was built on.
pub(super) struct Cure {
    pub at: usize,
    pub commit: String,
    pub base: usize,
}

// The chain's `[blocking]` hand-ins that a prefix lacking one runs with, oldest first. What each was built on is read from the logs under
// `common`.
pub(super) fn of(
    common: &Path,
    snap: &Snap,
    lane: &[Value],
    hand_ins: &[log::HandIn],
) -> Vec<Cure> {
    let (pool, apart) = (log::pool(common), built::rows(common));
    crate::snapshot::direct::blocking(snap.tree, snap.s, snap.chain, hand_ins)
        .into_iter()
        .filter_map(|(_, commit)| {
            let at = snap.chain.iter().position(|x| *x == commit)?;
            ejectable(snap.tree, &commit, lane).then(|| Cure {
                at,
                base: base(snap.chain, &built_on(&pool, &apart, &commit)),
                commit,
            })
        })
        .collect()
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
    lacking(cures, k).iter().any(|c| c.base > k)
}
