// A red change left on `staging` with its repair fixed on top: the correctness tier ejected it and its revert could not be made (an
// `integrate` entry of a tier snapshot, `why` `on-top` or `revert`), so every chain through it is red until the repair is in.
// [`standing`] names each such change of a chain, its entry, and the repair the chain holds after it, where it does. Read by:
//
// - `waits.rs`: with no repair on the chain the snapshot is cut short of the change, as of a hand-in whose dependency is out;
// - `carry.rs`: a cut another wait makes between the change and its repair is carried through the repair;
// - `red.rs`: a bisection's prefix between them runs with the repair applied, and a failing case the entry names is charged to no
//   other change (`red/on_top.rs`).
//
// Without this a snapshot cut between the two is red in the case already filed, and an innocent change behind it is ejected for it.
//
// The repair is the hand-in whose `done` line names the entry (`repair_of`); one ejected in its turn is answered by its own repair.
// A hand-in that only shares the task is none, since a task may hand in two halves. An entry or a change answered moot stands no
// longer.

use std::path::Path;

use l7r_lane::lane_log::{ejected, mooted, names};
use l7r_queue::builder_queue::repairs::{staged::WHY_ON_TOP, INTEGRATE};
use serde_json::Value;

use super::waits::repair_of;

// The `why` of an entry whose revert stopped (`eject_revert.rs`'s `cannot`).
const WHY_REVERT: &str = "revert";

// One such change of a chain.
#[derive(Debug, Clone)]
pub(super) struct Unreverted {
    // Its chain index and commit.
    pub at: usize,
    pub change: String,
    // Its repair entry, whole, and that entry's id.
    pub entry: Value,
    pub repair: String,
    // The repair the chain holds: its index and commit.
    pub fixed: Option<(usize, String)>,
}

// The unreverted red changes of `chain` that stand, from the repair entries under `common` and both logs.
pub(super) fn standing(
    common: &Path,
    chain: &[String],
    pool: &[Value],
    lane: &[Value],
) -> Vec<Unreverted> {
    let mut all = entries(common, chain, pool, lane);
    all.retain(|u| !answered(pool, u));
    all
}

// Whether `u`'s repair, or `u` itself, was answered moot.
pub(super) fn answered(pool: &[Value], u: &Unreverted) -> bool {
    mooted(pool, &u.repair).is_some() || crate::moot::change_mooted(pool, &u.change)
}

// Those changes, the ones answered moot with them.
pub(super) fn entries(
    common: &Path,
    chain: &[String],
    pool: &[Value],
    lane: &[Value],
) -> Vec<Unreverted> {
    crate::repairs::read(common)
        .into_iter()
        .filter(|e| {
            let is = |k: &str, v: &str| e[k] == v;
            is("kind", INTEGRATE)
                && (is("why", WHY_ON_TOP) || is("why", WHY_REVERT))
                && e["batch"].as_str().is_some_and(|b| b.starts_with("check-"))
        })
        .filter_map(|entry| {
            let repair = entry["repair"].as_str()?.to_owned();
            let named = entry["ejected"][0].as_str()?;
            let at = chain.iter().position(|c| names(c, named))?;
            let change = chain[at].clone();
            let fixed = answer(chain, pool, lane, &repair, at);
            Some(Unreverted {
                at,
                change,
                entry,
                repair,
                fixed,
            })
        })
        .collect()
}

// The hand-in of `chain` after index `after` that answers `repair` and stands: one ejected since is followed to its own repair's,
// always further along the chain.
fn answer(
    chain: &[String],
    pool: &[Value],
    lane: &[Value],
    repair: &str,
    after: usize,
) -> Option<(usize, String)> {
    pool.iter()
        .filter(|l| l["event"] == "done" && l["repair_of"] == repair)
        .filter_map(|l| l["commit"].as_str())
        .filter_map(|c| chain.iter().position(|x| names(x, c)))
        .filter(|j| *j > after)
        .filter_map(|j| {
            let commit = &chain[j];
            if !ejected(commit, lane) {
                return Some((j, commit.clone()));
            }
            let next = repair_of(lane, commit);
            (!next.is_empty())
                .then(|| answer(chain, pool, lane, &next, j))
                .flatten()
        })
        .min()
}
