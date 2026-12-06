//! THE LANE DRAINED (468 T275): on 2026-12-06 lane-228, lane-229 and lane-230 landed by 08:55Z, both queues emptied with no builder
//! in flight and no pick, and the coordinator's one `make lane-wait` (started 08:20Z) was still waiting at 13:19Z - 4.4 hours with
//! nothing owed, so the session never woke to report or move on. Every wake before this one names something the lane or the pool
//! still holds; a lane with nothing left holds nothing to name. So each poll the wait also asks whether the lane is IDLE ([`idle`]) -
//! no builder's tree held, no batch open, `staging` and `develop` both held by `origin/main`, no hand-in waiting, no repair open and
//! `make builder-next` offering nothing - and wakes once where it is idle over an `origin/main` it was not idle over as the wait
//! started ([`Seen`]). Keyed by main's tip, so a wait armed again over the same idle lane is quiet, and each batch landed that leaves
//! the lane idle wakes it once. A DECISION: a batch landed with work still in the lane wakes nothing (468 T129's ruling stands; the
//! landed line is summed up ahead of the next wake).

use std::path::Path;
use std::process::Command;

use l7r_shared::base_refused::{tip, MAIN};

/// The branches `origin/main` must hold for the lane to be drained: the hand-ins' and the correctness tier's (461 plan D16).
const BRANCHES: [&str; 2] = ["refs/heads/staging", "refs/heads/develop"];

/// Whether `origin/main` (`main`) holds commit `c` under `common`.
fn holds(common: &Path, c: &str, main: &str) -> bool {
    l7r_shared::spawn::output(Command::new("git").arg("-C").arg(common).args([
        "merge-base",
        "--is-ancestor",
        c,
        main,
    ]))
    .is_ok_and(|o| o.status.success())
}

/// `origin/main`'s tip where the lane under `common` is idle - no builder's tree held, no batch of the lane's log open, `staging`
/// and `develop` held by `origin/main` (a branch not made is none to land), no hand-in waiting, no repair open, and `pick` (what
/// `make builder-next` offers, [`super::offer::pick`]) empty; none otherwise, or with no `origin/main`. Cheapest first.
#[must_use]
pub fn idle(common: &Path, pick: &dyn Fn() -> Vec<String>) -> Option<String> {
    let held = l7r_shared::builder_pool::read(common)
        .iter()
        .any(|t| !t.free());
    let lane = super::lane_only(crate::log::read(common));
    if held
        || crate::log::batches(&lane)
            .iter()
            .any(crate::log::Batch::open)
    {
        return None;
    }
    let main = tip(common, MAIN)?;
    let landed = BRANCHES
        .iter()
        .all(|b| tip(common, b).is_none_or(|t| holds(common, &t, &main)));
    let quiet = landed
        && super::waiting_on(common).is_empty()
        && l7r_shared::builder_queue::repairs::open(common).is_empty();
    (quiet && pick().is_empty()).then_some(main)
}

/// One wait's reading of the drain: the `origin/main` the lane was idle over as the wait started (the session has seen it), none
/// where it was not idle.
pub struct Seen {
    before: Option<String>,
}

impl Seen {
    /// The drain as the wait starts.
    #[must_use]
    pub fn start(d: Option<&dyn Fn() -> Option<String>>) -> Self {
        Self {
            before: d.and_then(|d| d()),
        }
    }

    /// The line owed where the lane is idle now over an `origin/main` it was not idle over as the wait started.
    #[must_use]
    pub fn poll(&self, d: &dyn Fn() -> Option<String>) -> Option<String> {
        let main = d().filter(|m| self.before.as_ref() != Some(m))?;
        let short = main.get(..10).unwrap_or(&main);
        Some(format!(
            "lane: the lane is idle - staging and develop landed on origin/main ({short}), no batch open or hand-in waiting, no builder or repair in flight, and make builder-next offers nothing; the next wake is the next work landed"
        ))
    }
}

#[cfg(test)]
mod tests;
