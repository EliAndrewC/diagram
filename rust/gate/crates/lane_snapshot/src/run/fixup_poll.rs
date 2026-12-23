// What the step does with an open batch that awaits its fix-up: the order of the calls is decided by [`next`], a function of their
// outcomes alone, so it is tested with no git and no `make`; [`act`] makes each call.

use std::collections::BTreeSet;

use serde_json::json;

use crate::log::{Batch, BatchState};
use crate::run::fixup::{head, late, reply_after, stuck, unbriefed, waits, KIND};
use crate::run::seam::{drive, Action};
use crate::run::{again, orphan, snapshot, Lane};

// The calls. The outcome of each is whether it did, or found, what its comment says.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(in crate::run) enum Do {
    // the end of an attempt that a killed runner left is written first (`orphan`)
    Adopt,
    // A red reply recorded after the fix-up's commit arrived asks for the fix-up again on that commit. The outcome is whether the
    // batch can still be read. Where it cannot (a log that cannot be read gives no line), the step stops: the batch as it was lacks
    // the lines just written, and would run the very attempt that must wait for the new fix-up.
    Settle,
    // a red reply recorded after a fix-up was asked for beside the review joins that one repair ([`reply_after`])
    Reply,
    // a head start, the lane's own lint fixes where they answer the whole repair, is kept back until the gate and the review are
    // both in, and then taken as the fix-up
    Held,
    // a fix-up whose brief the runner put off to the gate's end, and never wrote, is briefed now ([`unbriefed`])
    Brief,
    // the fix-up's commit is still waited for
    Waits,
    // the batch is ended, because main holds every change of it ([`stuck`])
    Supersede,
    // past the ceiling of the wait, the fix-up is asked for again
    Reowe,
    // the tier review's reply is still waited for, so that the attempt has both the reply and the fix-up
    Reviewing,
    // the attempt is run; the batch reads `gating` from here
    Run,
}

// The next call after `outs`, or the end: whether the step's turn went to the batch. `fixing` is whether the batch awaits a fix-up.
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

// The open batch `b` asked, under the step's lock of the lane's tree: where it awaits its fix-up and the commit has arrived, its
// changes are run as its next attempt with the commit on top. True where that ran, where the end of a killed runner's attempt was
// written, or where every change is on `origin/main` already and the batch was ended as superseded.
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

// One call, over the batch as last read: `fresh` once [`Do::Settle`] has read it again, `was` until then.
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
