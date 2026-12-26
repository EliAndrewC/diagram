// A snapshot reaches a red's mend. Where a red was found mended on `staging`, a prefix cut between the red and the mend, by a
// `[blocking]` hand-in taken first (`first.rs`) or by a wait (`waits.rs`), is red again in the same lines and searched again. So such
// a cut is carried on. The mend is known in two ways:
//
// - by a green `recheck` line (`red/tip.rs`): the red snapshot stands on the chain at or before the cut, and the tip its red tests
//   passed at after it. The cut is carried to that tip. `develop` may hold the red snapshot itself, moved over it by hand: every cut
//   then holds the red (check-3925, 2026-12-25).
// - by an unreverted red change of the prefix answered moot (`unreverted.rs`), itself or by a later repair of its repair, as
//   `make repair-moot` answers it by hand. It names no mend, so the cut is carried to `staging`'s tip; but where a green `recheck`
//   line answered that repair, its tip is the mend.
//
// A prefix may hold several mended reds, and must hold the mend of each, so every one is asked, the furthest mend is taken, and the
// longer prefix is asked again. One whose mend the prefix holds already says nothing of the others: check-4052 was cut short of
// r724's mend because an earlier red's stood in it (2026-12-26). A red change fixed on top further on counts by its repair too.
//
// A cut is not carried over an open red, an unreverted change with neither repair nor moot: the longer prefix is red in that one's
// tests, and the shorter in the mended one's. Nothing is run then until the open one is answered (check-4051 ran 6.4 minutes for it).

use std::path::Path;

use serde_json::Value;

use super::chain;
use super::unreverted::{self, Unreverted};
use crate::log;

// The commit the cut `to` of the chain `develop` `d`..`s` is carried to (the module's doc); none where it stands, and `d` itself, where
// nothing is run, where an open red lies on the way.
// PROCESS: LANE_CARRIED_PAST_A_STICK.cut_carried_through_repair
// PROCESS: RED_CHARGED_TO_ITS_CAUSE.mended_red_ends_search
pub(super) fn past(
    common: &Path,
    tree: &Path,
    own: &[Value],
    (d, s): (&str, &str),
    to: &str,
) -> Option<String> {
    let chain = chain(tree, d, s);
    let at = |sha: &Value| chain.iter().position(|c| Some(c.as_str()) == sha.as_str());
    let p = chain.iter().position(|c| c == to)?;
    let greens: Vec<&Value> = own
        .iter()
        .filter(|l| l["event"] == crate::moot::RECHECK && l["code"] == 0 && l["part"] != true)
        .collect();
    let (pool, lane) = (crate::log::pool(common), log::read(common));
    let reds = unreverted::entries(common, &chain, &pool, &lane);
    // each mended red's place on the chain and its mend's
    let answered = |u: &Unreverted| {
        let passed = greens.iter().filter(|l| l["repair"] == u.repair.as_str());
        let passed = passed.filter_map(|l| at(&l["staging"])).max();
        u.moot.then(|| passed.unwrap_or(chain.len() - 1))
    };
    let seen = greens.iter().filter_map(|l| {
        let mend = at(&l["staging"])?;
        let in_develop = || {
            let red = l["snapshot"].as_str()?;
            super::red::held::holds(tree, d, red).then_some(0)
        };
        Some((at(&l["snapshot"]).or_else(in_develop)?, mend))
    });
    let mends: Vec<(usize, usize)> = reds
        .iter()
        .filter_map(|u| Some((u.at, u.fixed.as_ref().map(|f| f.0).or_else(|| answered(u))?)))
        .chain(seen)
        .collect();
    let mut end = p;
    while let Some(j) = mends
        .iter()
        .filter(|(red, mend)| *red <= end && *mend > end)
        .map(|(_, mend)| *mend)
        .max()
    {
        end = j;
    }
    if end == p {
        return None;
    }
    let open = |u: &Unreverted| u.at <= end && u.fixed.is_none() && !u.moot;
    Some(if reds.iter().any(open) {
        d.to_owned()
    } else {
        chain[end].clone()
    })
}
