// The lane drained: the one wake for a lane with nothing left to do. Every other wake names something the lane or the pool still
// holds, and a drained lane holds nothing to name, so without this one the session would sleep on after its last batch landed.
//
// Each poll the wait asks whether the lane is idle ([`idle`]), and wakes once where it is idle over an `origin/main` it was not
// idle over as the wait started ([`Seen`]). The key is main's tip, so a wait started again over the same idle lane is quiet, and
// each batch whose landing leaves the lane idle wakes it once. A batch that lands with work still in the lane wakes nothing: its
// landed line goes in no wake.

use std::path::Path;
use std::process::Command;

use karo_lane::clone_refused::{tip, MAIN};

// The branches `origin/main` must hold for the lane to be drained: the hand-ins' and the correctness tier's.
const BRANCHES: [&str; 2] = ["refs/heads/staging", "refs/heads/develop"];

// Whether `origin/main` (`main`) holds commit `c` under `common`.
fn holds(common: &Path, c: &str, main: &str) -> bool {
    karo_os::spawn::output(Command::new("git").arg("-C").arg(common).args([
        "merge-base",
        "--is-ancestor",
        c,
        main,
    ]))
    .is_ok_and(|o| o.status.success())
}

// `origin/main`'s tip where the lane under `common` is idle: no builder's tree held, no batch of the lane's log open, `staging`
// and `develop` held by `origin/main` (a branch that does not exist has nothing to land), no hand-in waiting, no repair open, and
// `pick` (what `make builder-next` offers, [`super::offer::pick`]) empty. None otherwise, or with no `origin/main`. The cheapest
// questions come first, because this is asked at every poll.
#[must_use]
pub fn idle(common: &Path, pick: &dyn Fn() -> Vec<String>) -> Option<String> {
    let held = karo_text::builder_pool::read(common)
        .iter()
        .any(|t| !t.free());
    // the log is read only past the held trees, since builders are at work through most polls
    if held {
        return None;
    }
    let mut log = super::seen::Seen::of(common);
    let lane = super::lane_only(log.read());
    if crate::log::batches(&lane)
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
        && crate::waiting::waiting_on(common).is_empty()
        && karo_queue::builder_queue::repairs::open(common).is_empty();
    (quiet && pick().is_empty()).then_some(main)
}

// One wait's reading of the drain: the `origin/main` the lane was idle over as the wait started, which the session has seen, or as the
// wait last said it drained; none where neither was.
pub struct Seen {
    told: Option<String>,
}

impl Seen {
    // The drain as the wait starts.
    #[must_use]
    pub fn start(d: Option<&dyn Fn() -> Option<String>>) -> Self {
        Self {
            told: d.and_then(|d| d()),
        }
    }

    // The line owed where the lane is idle now over an `origin/main` not told of.
    #[must_use]
    pub fn poll(&mut self, d: &dyn Fn() -> Option<String>) -> Option<String> {
        let main = d().filter(|m| self.told.as_ref() != Some(m))?;
        self.told = Some(main.clone());
        let short = main.get(..10).unwrap_or(&main);
        Some(format!(
            "lane: the lane is idle - staging and develop landed on origin/main ({short}), no batch open or hand-in waiting, no builder or repair in flight, and make builder-next offers nothing; the next wake is the next work landed"
        ))
    }
}

#[cfg(test)]
mod tests;
