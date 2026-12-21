// THE STEP'S ASK OF A BATCH AWAITING ITS FIX-UP, BEHIND THE SEAM (feature 491 T06; plan D1, D6): [`super::poll`]'s order as a decider
// - each [`Do`] one call, its outcome whether it did or found what its name says - in the order the calls had inline, unchanged.

use std::collections::BTreeSet;

use serde_json::json;

use crate::log::{Batch, BatchState};
use crate::run::fixup::{head, late, reply_after, stuck, unbriefed, waits, KIND};
use crate::run::seam::{drive, Action};
use crate::run::{again, orphan, snapshot, Lane};

// What the actor does, one call each, and what its outcome says.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(in crate::run) enum Do {
    // an attempt a killed runner left, its end written first (477 T646, `orphan`): adopted
    Adopt,
    // a red reply recorded after the fix-up's commit arrived owes it again on that commit, and the second is squashed (468 T40): the
    // batch still readable. One `settle` has just written is read again; were none read (a log `lane_log::lines_of` cannot read
    // gives no line), stop: the batch as it was lacks the lines settle wrote, and would run the attempt the re-owed fix-up must wait
    // for (lane-77 f125)
    Settle,
    // a red reply recorded after a fix-up owed beside the review joins that one repair (468 T30, [`reply_after`])
    Reply,
    // a head start made beside the review and whole, taken once that gate and the reply are in (468 T207, f262): held still
    Held,
    // a fix-up the runner held for its brief at a gate's end that never briefed it (468 T97, [`unbriefed`]): briefed now
    Brief,
    // the fix-up's commit still waited for
    Waits,
    // ended where main holds every change (464 T158, [`stuck`])
    Supersede,
    // ... else said again past the ceiling
    Reowe,
    // the tier review's reply still waited for (468 T25), so the attempt reads both
    Reviewing,
    // the attempt run, the batch reading `gating` from here (464 T82)
    Run,
}

// THE DECIDER: the next call after `outs`, or whether the step's turn went to the batch. `fixing`: it awaits its fix-up at all.
#[expect(
    clippy::trivially_copy_pass_by_ref,
    reason = "a decider `drive` calls, which hands every description by reference"
)]
pub(in crate::run) fn next(fixing: &bool, outs: &[(Do, bool)]) -> Action<Do, bool> {
    if !fixing {
        return Action::End(false);
    }
    let Some(last) = outs.last() else {
        return Action::Do(Do::Adopt);
    };
    match last {
        (Do::Adopt | Do::Supersede, true) | (Do::Run, _) => Action::End(true),
        (Do::Adopt, false) => Action::Do(Do::Settle),
        (Do::Settle, true) => Action::Do(Do::Reply),
        (Do::Settle, false) | (Do::Reowe, _) | (Do::Reviewing, true) => Action::End(false),
        (Do::Reply, _) => Action::Do(Do::Held),
        (Do::Held, false) => Action::Do(Do::Brief),
        (Do::Held, true) | (Do::Brief, _) => Action::Do(Do::Waits),
        (Do::Waits, true) => Action::Do(Do::Supersede),
        (Do::Waits, false) => Action::Do(Do::Reviewing),
        (Do::Supersede, false) => Action::Do(Do::Reowe),
        (Do::Reviewing, false) => Action::Do(Do::Run),
    }
}

// THE STEP'S ASK of the open batch `b` (the lane's tree's lock the step's): where it awaits its fix-up and the commit arrived, its
// changes run as its next attempt, the commit on top; true where it ran - or where, still waiting, every change is on `origin/main`
// and it ended as superseded ([`stuck`], 464 T158; a wait past the ceiling said again there).
//
// # Errors
//
// The run's own.
pub(in crate::run) fn poll(l: &Lane, b: &Batch) -> Result<bool, String> {
    let mut fresh: Option<Batch> = None;
    drive(&(b.state == BatchState::Fixing), next, |a| {
        Ok((a, act(l, b, &mut fresh, a)?))
    })
}

// THE ACTOR: one call over the batch as last read (`fresh`, once `settle` wrote a line of it, else `was`).
fn act(l: &Lane, was: &Batch, fresh: &mut Option<Batch>, a: Do) -> Result<bool, String> {
    let b = fresh.as_ref().unwrap_or(was);
    match a {
        Do::Adopt => orphan::adopt(l, b, std::process::id()),
        Do::Settle => {
            *fresh = late::fresh(l, b)?;
            Ok(fresh.is_some())
        }
        Do::Reply => {
            let units = snapshot::review::reply_units(l.common, b);
            reply_after(l, b, &units).map(|()| true)
        }
        Do::Held => head::held(l, b),
        Do::Brief => unbriefed::brief(l, b),
        Do::Waits => Ok(waits(l, b)),
        Do::Supersede => stuck::superseded(l, b),
        Do::Reowe => stuck::reowe(l, b).map(|()| true),
        Do::Reviewing => Ok(snapshot::review::waits(l.common, b)),
        Do::Run => {
            l.append("taken", &json!({"batch": b.id, "why": KIND}))?;
            let left = crate::left::remaining(b, &BTreeSet::new());
            again(l, b, &left).map(|()| true)
        }
    }
}

#[cfg(test)]
mod tests;
