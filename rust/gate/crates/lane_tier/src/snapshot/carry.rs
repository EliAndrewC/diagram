// Where a hand-in waits (`waits.rs`) and the snapshot is cut short of it, the cut is carried further in three cases, and else
// stands:
//
// 1. The prefix holds a commit that an earlier bisection was stuck on (`red/stuck.rs`'s `owed` line). Each eject revert in the
//    prefix (a `revert` line on `staging`) whose repair the chain holds after the cut carries the cut through that repair, again
//    over the longer prefix until none does. The repair is a hand-in, not ejected itself, that answers the eject's repair entry
//    (`repair_of`) or shares the reverted hand-in's tasks. This charges no dependent for running without its dependency, because
//    the record's charge passes over a change that waits (`red.rs`'s `charge`), and a prefix with a stuck commit is never
//    bisected.
// 2. `make tier-carry C= REASON=` carried the tier past a commit of the chain on the round arbiter's ruling (one [`EVENT`] line,
//    `tier_carry.rs`): a cut at or before that commit is carried to the whole snapshot.
// 3. The prefix holds a red change whose revert could not be made, and the chain holds its repair after the cut
//    (`unreverted.rs`). The cut is carried through that repair, stuck or not, since no ejection takes the change out and the
//    prefix is red until it holds the repair. It is carried on through the revert of each ejected change it then holds. The
//    hand-ins carried past their wait in this way are charged with nothing (`red/on_top.rs`).
//
// Without the first case the tier would stand still: a cut at the eject revert of a change `develop` holds is red by construction
// (`reverts.rs`), a cut that ran red is not run again, and the repair that puts the change back, after the cut, would never be
// run.
//
// The first case carries the cut only through the repairs and never to the whole tip, so that a later red hand-in, which no stuck
// chain bisects, does not hold back a prefix that could move `develop`.

use std::path::Path;

use l7r_gate_land_base::branches::STAGING;
use l7r_lane::lane_log::{ejected, names, HandIn};
use serde_json::Value;

use super::red::{self, stuck};
use super::{chain, unreverted, waits};
use crate::log;
use crate::tier::EVENT;

// The commit that the snapshot `develop` `d`..`whole`, cut at `to` by a wait, runs to (the module's doc): `to` where no case
// holds.
pub(super) fn past(
    common: &Path,
    tree: &Path,
    own: &[Value],
    d: &str,
    whole: &str,
    to: &str,
) -> String {
    let chain = chain(tree, d, whole);
    let pos = chain.iter().position(|c| c == to);
    let carried = own
        .iter()
        .filter(|l| l["event"] == EVENT)
        .filter_map(|l| l["change"].as_str())
        .filter_map(|c| chain.iter().position(|x| names(x, c)))
        .any(|k| pos.is_none_or(|p| p <= k));
    if carried {
        return whole.to_owned();
    }
    let Some(mut p) = pos else {
        return to.to_owned();
    };
    let lane = log::read(common);
    let pool = crate::log::pool(common);
    p = through(common, &chain, &pool, &lane, p);
    if stuck::standing(&lane, &chain[..=p]).is_none() {
        return chain[p].clone();
    }
    let all = log::hand_ins(&pool);
    while let Some(j) = chain[..=p]
        .iter()
        .filter_map(|c| repair_after(&chain, &all, &lane, c))
        .max()
        .filter(|j| *j > p)
    {
        p = j;
    }
    chain[p].clone()
}

// Case 3: the chain index the cut at `p` is carried to - `p` where the prefix through it holds no unreverted red change whose repair
// stands after it.
fn through(common: &Path, chain: &[String], pool: &[Value], lane: &[Value], p: usize) -> usize {
    let fixes: Vec<(usize, usize)> = unreverted::standing(common, chain, pool, lane)
        .into_iter()
        .filter_map(|u| Some((u.at, u.fixed?.0)))
        .collect();
    let within = |spans: &[(usize, usize)], p: usize| {
        let ends = spans.iter().filter(|(i, j)| *i <= p && p < *j);
        ends.map(|(_, j)| *j).max()
    };
    let Some(mut to) = within(&fixes, p) else {
        return p;
    };
    let reverts = red::spans(chain, lane);
    let reverts: Vec<(usize, usize)> = reverts.iter().map(|(i, _, j, _)| (*i, *j)).collect();
    while let Some(next) = within(&fixes, to).max(within(&reverts, to)) {
        to = next;
    }
    to
}

// The chain index of the repair of the eject revert `c` (none where `c` is no revert on `staging` or the chain holds no repair of it
// after it): the first hand-in, not ejected, that answers the eject's repair entry or shares the reverted hand-in's tasks.
fn repair_after(chain: &[String], all: &[HandIn], lane: &[Value], c: &str) -> Option<usize> {
    let x = lane
        .iter()
        .rev()
        .find(|l| l["event"] == "revert" && l["branch"] == STAGING && l["to"] == c)?["reverted"]
        .as_str()?;
    let repair = waits::repair_of(lane, x);
    let hx = all.iter().find(|h| names(&h.commit, x));
    let at = chain.iter().position(|k| k == c)?;
    all.iter()
        .filter(|o| !names(&o.commit, x) && !ejected(&o.commit, lane))
        .filter(|o| {
            (!repair.is_empty() && o.repair_of.as_deref() == Some(repair.as_str()))
                || hx.is_some_and(|h| o.shares(h))
        })
        .filter_map(|o| chain.iter().position(|k| names(k, &o.commit)))
        .filter(|j| *j > at)
        .min()
}
