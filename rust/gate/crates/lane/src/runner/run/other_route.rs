//! THE TICKS OF A HAND-IN MAIN REACHED BY ANOTHER ROUTE (feature 461 T235): `log::landed_on` reads a hand-in landed where main holds
//! its commit, ticked or not - a hand push, the coordinator's direct route, a batch's push before its runner was killed - and every
//! reader then drops it with no landing: the step deletes its done ref, the snapshot's `of_snapshot` leaves it out, and a batch's
//! ALREADY ON MAIN path (`snapshot.rs`, 464 T77; `run_batch`'s step 1) lands it with no run. So its tasks stood open on main for
//! good; T233 ticked only what `snapshot/direct.rs` itself pushed. Here, each such hand-in whose commit the lane's tree (brought to
//! `origin/main`) holds and whose tasks main leaves open is ticked there by the landing's tick, no gate - main already holds the
//! work, its checks the route's - in ONE commit pushed to main (`direct::tick_held`, T233's ticks, the model). A tick or a push that
//! does not go is ONE `owed` line naming the `make tick` to run; it is not retried (the caller drops the hand-in either way, as
//! before: main holds its work). A hand-in a later one of its task superseded is never ticked here: the newer is the task's. Only
//! the tasks its commit's message completes are ticked (461 T247: 22a0b96ac6's done line ticked 461 T198 and T202, which its
//! `Leaves open:` line kept open, 336b688000).

use std::collections::BTreeSet;
use std::path::Path;

use serde_json::json;

use super::{all_hand_ins, held_by, Lane};
use crate::log::{self, HandIn};
use crate::snapshot::direct;

/// The `why` of the `owed` line a tick not made writes.
pub const OWED: &str = "other-route-tick";

/// Those of `hand_ins` read `landed` that `dir`'s `rev` holds by commit, not superseded among `all`, each narrowed to the tasks its
/// message completes ([`direct::completed`], 461 T247), with such a task `rev` leaves open.
fn open_on(
    dir: &Path,
    rev: &str,
    (hand_ins, all): (&[HandIn], &[HandIn]),
    landed: &BTreeSet<String>,
) -> Vec<HandIn> {
    let on: Vec<&HandIn> = hand_ins
        .iter()
        .filter(|h| landed.contains(&h.commit) && !log::superseded(h, all))
        .collect();
    let commits: Vec<String> = on.iter().map(|h| h.commit.clone()).collect();
    let held = held_by(dir, rev, &commits);
    on.into_iter()
        .filter(|h| held.contains(&h.commit))
        // only what its message completes (461 T247): a measurement's left-open task asks no tree and no tick at each step
        .map(|h| direct::completed(dir, h))
        .filter(|h| {
            let text = l7r_shared::speckit::tasks::all_text_at(dir, rev, &h.feature);
            h.tasks
                .iter()
                .any(|t| !l7r_shared::speckit::tasks::archived(&text, t))
        })
        .collect()
}

/// The ticks (the module's doc) of those of `hand_ins` read `landed`, made in the lane's `tree` at `origin/main`; `at` names the
/// batch, or the step, in the note and the `owed` line.
///
/// # Errors
///
/// An `owed` line that could not be written.
pub(super) fn tick(
    l: &Lane,
    tree: &Path,
    at: &str,
    hand_ins: &[HandIn],
    landed: &BTreeSet<String>,
) -> Result<(), String> {
    let all = all_hand_ins(l.common);
    let open = open_on(tree, "HEAD", (hand_ins, &all), landed);
    if open.is_empty() {
        return Ok(());
    }
    let on: Vec<&HandIn> = open.iter().collect();
    let note = format!("landed on main by another route (a hand push or the direct route) - ticked by the lane ({at}), no gate");
    let how = format!("the lane, on main by another route: {at}");
    let (_, why, _) = direct::tick_held(tree, &on, &note, &how, &direct::push);
    if why.is_empty() {
        return Ok(());
    }
    let said = format!(
        "lane: {} reached main by another route, but not every tick ({at}): {} - tick each by `make tick F= T= NOTE=`",
        super::named(&on),
        why.join("; ")
    );
    l.append("owed", &json!({"why": OWED, "at": at, "line": said}))
}

/// THE STEP'S TICKS (`super::step`, before it deletes the landed hand-ins' done refs): asked of the clone's `origin/main` first, so a
/// step with nothing to tick brings no tree; else the lane's tree brought to `origin/main` and [`tick`] there.
///
/// # Errors
///
/// The tree could not be brought, or an `owed` line could not be written.
pub(super) fn at_step(
    l: &Lane,
    hand_ins: &[HandIn],
    landed: &BTreeSet<String>,
) -> Result<(), String> {
    let all = all_hand_ins(l.common);
    if open_on(&l.clone_dir(), "origin/main", (hand_ins, &all), landed).is_empty() {
        return Ok(());
    }
    let tree = super::bring::reset(l, "the step")?;
    tick(l, &tree, "the step", hand_ins, landed)
}
