//! AN OWED REPAIR WHOSE CHANGE `origin/main` ALREADY HOLDS, closed by the lane on its own (477 T115). WHY: on 2026-12-07 repair r329
//! (integrate, lane-267, 5b145f35a1 ejected `with` r328) stayed owed from 14:05Z to past 16:00Z while 5b145f35a1, with 477 T91's
//! carry c95a7d6971 putting its line back, already stood on `origin/main` - the correctness tier's batch behind it waited on it,
//! `make builder-tree` held the next tree for it, and its builder found nothing to do (`make builder-done ALREADY_BUILT=`). `make
//! repair-moot` closes such an entry, but only by hand.
//!
//! [`held_by_main`] answers each such entry as `make repair-moot` does ([`super::moot`], its moot line and its checks), asked by the
//! runner's sweep after every step (`crate::moves::sweep`) and by `make builder-next` before it reads the queue
//! (`crate::moves::before_next`). An entry is the lane's to close only where nothing is left to judge:
//! - OPEN and EJECTED - the queue's reader lists it (`repairs::open`) and an `eject` line names it: the entries filed with no eject
//!   (a `why` `main`, a hold, a red alone batch, a fix-up - [`super::routine`] closes an ended batch's) are about more than a change;
//! - EVERY CHANGE ON `origin/main` by [`super::on_base`]'s two tests (its patch there, its added code lines standing) - a change
//!   on `staging` alone is left: the queue passes that over naming `make repair-moot` (468 T53), and it is on its way, not landed;
//! - NOT AN ARBITER'S RULING ASKING WORK - [`staged::asks_no_process`], as `make repair-moot` refuses it;
//! - NO BUILDER HOLDS IT - a pool tree held for its tasks (the queue's `in flight`): a DECISION, its builder's own `make
//!   builder-done ALREADY_BUILT=` answers it, where closing it under that builder would refuse its hand-in as "not open".

use std::path::Path;

use l7r_shared::builder_queue::repairs::{self, staged};
use serde_json::Value;

use super::{moot, on_base, Closed, MAIN, ON_MAIN};

/// Every open, ejected repair of the lane under `common` whose changes all stand on `origin/main` (the module's doc), answered moot
/// on `reason` at `now`: each one closed.
#[must_use]
pub fn held_by_main(common: &Path, reason: &str, now: &str) -> Vec<Closed> {
    let open = repairs::open(common);
    if open.is_empty() {
        return Vec::new();
    }
    let lane = l7r_shared::lane_log::lines_of(&common.join("l7r-lane/lane.jsonl"));
    let held = l7r_shared::builder_pool::read(common);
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
