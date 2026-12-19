// THE REPAIR A RED ALREADY STANDS ON (489 T77): the entry of one `why` sharing a unit with the red, so no second builder is sent for
// it. An OPEN one, as before; else one HANDED IN SINCE THE SNAPSHOT WAS CUT: a `done` line of the pool's log answers it with a commit
// `staging` holds, the snapshot lacks and nothing has ejected since. The next snapshot holds that commit and judges it: red again, its
// repair is then one the snapshot holds, which joins nothing, and the red is filed. WHY: check-3128 (2026-12-18T15:31:23Z) filed r622
// for develop's red in land's tests 62 s after r621's fix of it, eee2948b90, reached `staging`; only open repairs were read, and
// r622's builder found the work built.

use std::path::Path;

use l7r_gate_land::land::branches::STAGING;
use l7r_shared::builder_queue::repairs;
use l7r_shared::lane_log::ejected;

use crate::log;

// The repair a red stands on: its id, and what the owed line calls it.
pub(super) struct Stands {
    pub id: String,
    pub said: String,
}

// The repair of `why` the red `units` of the snapshot `s` stand on (the module's doc), read in `tree`; none where the red is its own.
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
            .any(|c| holds(c, STAGING) && !holds(c, s) && !ejected(c, &lane))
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
