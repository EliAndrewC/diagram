//! A CUT CARRIED PAST A STUCK EJECT REVERT (477 T500): where a hand-in waits (`waits.rs`) and the snapshot is cut short of it, the cut
//! is carried further in two cases, else it stands:
//!
//! 1. The prefix holds a commit an earlier bisection was stuck on (`red/stuck.rs`'s `owed` line): it is never bisected or ejected
//!    from while that commit stands, so a dependent run without its dependency is charged nothing. Each eject revert of the prefix
//!    (a `revert` line on `staging`) whose repair the chain holds after the cut - a hand-in answering the eject's repair entry
//!    (`repair_of`) or sharing the reverted hand-in's tasks, not ejected itself - carries the cut through that repair, again over the
//!    longer prefix until none does.
//! 2. `make tier-carry C= REASON=` carried the tier past a commit of the chain on the round arbiter's ruling (one [`EVENT`] line,
//!    `end/tier_carry.rs`): a cut at or before it is the whole snapshot.
//!
//! WHY: on 2026-12-13 check-2527 to check-2536 (~10 min each) snapshotted `staging` cut at dcd61d460b, the lane's eject revert of 485
//! T18, which `develop` held - the prefix reverting it, red by construction (`reverts.rs`) - because 477 T493 waited on 477 T450,
//! whose revert came next; r500's 3c6e616e31, putting T18 back, stood after the cut and was never run. The round arbiter's ruling
//! ask:tier-dcd61d460b-stuck said to carry the tier on that head, and no command did (ask:tier-dcd61d460b-no-carry).
//!
//! A DECISION of T500 (the record silent): case 1 carries the cut only through the repairs, never to the whole tip, so a later red
//! hand-in, which no stuck chain bisects, does not hold a prefix that could move `develop`.

use std::path::Path;

use l7r_gate_land::land::branches::STAGING;
use l7r_shared::lane_log::{ejected, names, HandIn};
use serde_json::Value;

use super::red::stuck;
use super::{chain, waits};
use crate::log;

/// The tier's line of a commit `make tier-carry` carried the tier past.
pub const EVENT: &str = "carried-past";

/// The commit the snapshot `develop` `d`..`whole`, cut at `to` by a wait, runs to (the module's doc): `to` where neither case holds.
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
    if stuck::standing(&lane, &chain[..=p]).is_none() {
        return to.to_owned();
    }
    let pool = log::lines_of(&common.join(l7r_shared::builder_queue::LOG));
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

/// The chain index of the repair of the eject revert `c` (none where `c` is no revert on `staging` or the chain holds no repair of it
/// after it): the first hand-in, not ejected, that answers the eject's repair entry or shares the reverted hand-in's tasks.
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
