// A snapshot reaches a red's mend. Where a red was found mended on `staging`, a prefix cut between the red and the mend, by a
// `[blocking]` hand-in taken first (`first.rs`) or by a wait (`waits.rs`), is red again in the same lines and searched again. So such
// a cut is carried on. The mend is known in two ways:
//
// - by a green `recheck` line (`red/tip.rs`): the red snapshot stands on the chain at or before the cut, and the tip its red tests
//   passed at after it. The cut is carried to that tip.
// - by an unreverted red change of the prefix answered moot (`unreverted.rs`), itself or by a later repair of its repair, as
//   `make repair-moot` answers it by hand. It names no mend, so the cut is carried to `staging`'s tip.

use std::path::Path;

use serde_json::Value;

use super::{chain, unreverted};
use crate::log;

// The commit the cut `to` of the chain `develop` `d`..`s` is carried to (the module's doc); none where it stands.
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
    let tip = own
        .iter()
        .filter(|l| l["event"] == crate::moot::RECHECK && l["code"] == 0)
        .filter(|l| at(&l["snapshot"]).is_some_and(|i| i <= p))
        .filter_map(|l| at(&l["staging"]))
        .max();
    if let Some(j) = tip {
        return (j > p).then(|| chain[j].clone());
    }
    let (pool, lane) = (crate::log::pool(common), log::read(common));
    let moot = unreverted::entries(common, &chain, &pool, &lane)
        .iter()
        .any(|u| u.at <= p && u.moot);
    (moot && p + 1 < chain.len()).then(|| s.to_owned())
}
