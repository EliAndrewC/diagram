// AN OWED REPAIR WHOSE CHANGE `origin/main` ALREADY HOLDS, closed by the lane on its own. `make repair-moot` closes such an entry too,
// but only when somebody runs it, and until then the correctness tier waits on the repair, `make builder-tree` holds a tree for it, and
// its builder finds nothing to do.
//
// [`held_by_main`] answers each such entry as `make repair-moot` does ([`super::moot`], its moot line and its checks). It is asked by
// the runner's sweep after every step (`crate::moves::sweep`) and by `make builder-next` before it reads the queue
// (`crate::moves::before_next`). An entry is the lane's to close only where nothing is left to judge:
// - OPEN and EJECTED: the queue's reader lists it (`repairs::open`) and an `eject` line names it. The entries filed with no eject are
//   about more than a change: a `why` `main`, a hold, a batch red alone, a fix-up ([`super::routine`] closes an ended batch's).
// - EVERY CHANGE ON `origin/main`, by [`super::on_base`]'s two tests (its patch there, its added code lines standing). A change on
//   `staging` alone is on its way and has not landed, so it is left; where its handout would apply nothing, the queue passes it over
//   and names `make repair-moot`.
// - NOT AN ARBITER'S RULING ASKING WORK ([`staged::asks_no_process`]), as `make repair-moot` refuses it.
// - NO BUILDER HOLDS IT: no pool tree is held for its tasks (the queue's `in flight`). Closing it under a builder would refuse that
//   builder's hand-in as "not open"; its own `make builder-done ALREADY_BUILT=` answers the entry.

use std::path::Path;

use karo_queue::builder_queue::repairs::{self, staged};
use serde_json::Value;

use super::{moot, on_base, Closed, MAIN, ON_MAIN};

// PROCESS: REPAIR_CLOSED_WITHOUT_BUILD.lane_closes_plain_cases
// Every open, ejected repair of the lane under `common` whose changes all stand on `origin/main` and that no builder holds, answered
// moot on `reason` at `now`: each one closed.
#[must_use]
pub fn held_by_main(common: &Path, reason: &str, now: &str) -> Vec<Closed> {
    // where a branch stands is asked once for them all; and `make builder-next` ranks over the same reading of the logs after this
    let _tips = karo_os::ref_tips::Reading::begin();
    let read = karo_queue::builder_queue::memo::reading(common);
    let open = repairs::open_read(&read).to_vec();
    if open.is_empty() {
        return Vec::new();
    }
    let lane = read.lane();
    let held = karo_text::builder_pool::read(common);
    let mut out = Vec::new();
    for r in open {
        let ejected = lane
            .iter()
            .any(|l| l["event"] == "eject" && l["repair"] == r.id.as_str());
        let in_flight = held
            .iter()
            .any(|t| t.feature == r.key && t.tasks.iter().any(|x| r.tasks.contains(x)));
        if !ejected
            || in_flight
            || r.kind == repairs::FIXUP
            || (r.why == "arbiter" && !staged::asks_no_process(&r.units))
        {
            continue;
        }
        let Ok(carried) = r
            .changes
            .iter()
            .map(|c| on_base(common, c, MAIN, ON_MAIN))
            .collect::<Result<Vec<Value>, _>>()
        else {
            continue;
        };
        let said = moot(common, Some(&r.id), Some(reason), now);
        if said.code == 0 {
            out.push(Closed {
                id: r.id,
                batch: r.batch,
                carried,
                said: said.stdout.trim_end().to_owned(),
            });
        }
    }
    out
}
