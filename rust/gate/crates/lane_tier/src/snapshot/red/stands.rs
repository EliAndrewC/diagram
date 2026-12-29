// The repair a red already stands on: the entry of one `why` that shares a unit with the red, so that no second builder is sent
// for it. It is an open one, or else one handed in since the snapshot was cut: a `done` line of the pool's log answers it with a
// commit that `staging` holds, that the snapshot lacks on git's own word and that nothing has ejected since. Reading only the open ones would send
// a builder for work that is already on `staging`. The next snapshot holds that commit and judges it: where it is red again the
// repair is one the snapshot holds, which joins nothing, and the red is filed.

use std::path::Path;

use karo_gate_land_base::branches::STAGING;
use karo_lane::lane_log::ejected;
use karo_queue::builder_queue::repairs;

use crate::log;

// The repair a red stands on: its id, and what the owed line calls it.
pub(super) struct Stands {
    pub id: String,
    pub said: String,
}

// The repair of `why` the red `units` of the snapshot `s` stand on (the module's doc), read in `tree`; none where the red is its own.
// PROCESS: RED_CHARGED_TO_ITS_CAUSE.mended_red_starts_no_builder
pub(super) fn on(
    common: &Path,
    tree: &Path,
    s: &str,
    why: &str,
    units: &[String],
) -> Option<Stands> {
    let open = repairs::open(common)
        .into_iter()
        .find(|r| r.why == why && r.units.iter().any(|u| units.contains(u)));
    if let Some(r) = open {
        return Some(Stands {
            said: format!("open repair {}", r.id),
            id: r.id,
        });
    }
    let (pool, lane) = (log::pool(common), log::read(common));
    let holds = |c: &str, rev: &str| {
        crate::git::git(tree, &["merge-base", "--is-ancestor", c, rev]).is_some()
    };
    let since = |id: &str| {
        pool.iter()
            .filter(|l| l["event"] == "done" && l["repair_of"] == id)
            .filter_map(|l| l["commit"].as_str())
            .any(|c| holds(c, STAGING) && crate::git::lacks(tree, s, c) && !ejected(c, &lane))
    };
    crate::repairs::read(common)
        .iter()
        .rev()
        .filter(|e| e["why"] == why)
        .filter(|e| {
            e["units"]
                .as_array()
                .is_some_and(|us| us.iter().any(|u| units.iter().any(|x| u == x.as_str())))
        })
        .filter_map(|e| e["repair"].as_str())
        .find(|id| since(id))
        .map(|id| Stands {
            id: id.to_owned(),
            said: format!("repair {id}, handed in on staging since this snapshot was cut"),
        })
}

#[cfg(test)]
mod tests;
