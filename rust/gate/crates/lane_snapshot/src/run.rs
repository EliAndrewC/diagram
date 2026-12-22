// THE BATCH STEP (499 T99, out of `l7r_gate_lane_batch`'s `run`): where no batch is open, a batch formed ([`form`]) and run - by
// the run `l7r_gate_lane_batch::run` holds, or as the develop-to-main tier's snapshot ([`snapshot`]) - and a killed or stopped
// runner's open batch resumed ([`resume`]). Every item and module of that run is read here as its own (the glob below), so the
// modules here name it as they did when they were its children (`super::Lane`, `crate::run::seam`).

use l7r_gate_lane_batch::run::sets::run_batch;
#[cfg_attr(
    not(test),
    expect(
        clippy::wildcard_imports,
        reason = "every item and module of that run is read here as its own, the tests' too"
    )
)]
use l7r_gate_lane_batch::run::*;
use serde_json::Value;

use crate::ask::{in_tree, ATTEMPTS};
use crate::attribute::Change;
use crate::lines::landed_line;
use crate::log::{self, Batch, HandIn};
use crate::{batch, tree_lock};

pub mod fixup_poll;
mod form;
pub mod snapshot;
// the hold-out, which the lane's flow test drives in its own world (497 T62)
use form::form;
pub use snapshot::{claims_held, hold_out, HeldOut};

// THE BATCH STEP: where no batch is open, D5's batch formed, its `batch` line written and the batch run; true where one ran.
// First the lane's tree's lock (461 T113, [`crate::tree_lock`]), tried: a hand landing holding the tree puts the whole step off to
// the next poll (false), so no batch is formed, no `batch` line sits open and the tree is not brought under it; held, it names the
// batch it runs for a hand landing's wait to say.
//
// # Errors
//
// The run's own (the module's doc), a line that could not be written, or the lock's file that cannot be opened.
pub fn step(l: &Lane) -> Result<bool, String> {
    // 489 T08: validation switched off (`l7r_lane::validation`) - no batch formed, run or resumed, no fix-up's commit or tier
    // review's reply taken, and no `declines` line, whose `owed` line would wake the session over a deliberate stop; an open batch
    // is parked as it stands, the next step after the switch is `on` again taking it up
    if l7r_lane::validation::off(l.common) {
        return Ok(false);
    }
    // 477 T314: the runner's build asked against the tools' ref as the step begins ([`bring::current`]), and the state that
    // declined the batch said ([`declines`])
    let mut asked = Asked {
        current: bring::current(l),
        declined: None,
    };
    let ran = form(l, &mut asked)?;
    declines::after(l, asked.declined.as_deref())?;
    // 477 T732: the step's parsed logs freed, their pages given back (`l7r_base`'s `arena.rs`)
    l7r_base::arena::trim();
    Ok(ran)
}

// What a step reads once and its callees share (477 T314): whether the runner was the tools' ref's build as the step began, and
// why the step declined to form a batch with hand-ins waiting, where it did.
pub struct Asked {
    pub current: bool,
    pub declined: Option<String>,
}

impl Asked {
    // The step declines for `why`.
    pub fn decline(&mut self, why: impl Into<String>) {
        self.declined = Some(why.into());
    }
}

// The `why` of a step whose runner's build is behind the tree's tool (461 T153).
pub const MOVED: &str = "the runner's build is behind the lane's tree's tool - it starts again on that build (461 T153)";

// RECOVERY's run (data-model.md): the open batch `b` of a killed or stopped runner, its `remaining` changes run as a new attempt on
// the tree brought to `origin/main` again - once the lane's tree's lock is had (461 T113): WAITED for, not tried, as the batch is
// open and only this resume runs it (the step passes an open batch by) - but a change a later hand-in of its task superseded
// (`log::superseded`, 461 T77), dropped from the batch: that hand-in is the fix that answers the stop, and the next batch takes it.
// A batch left with none ends with its `landed` line, nothing landed (462-2 ran 0075e5fa37 three times more after cf6a3887ee
// superseded it, 2026-11-28).
//
// # Errors
//
// A remaining change no hand-in of the pool's log names, the run's own, or the lock's file that cannot be opened.
pub fn resume(l: &Lane, b: &Batch, remaining: &[String]) -> Result<(), String> {
    resumed(l, b, remaining, &|l, id| outrun(l, id, false))
}

// [`resume`], its runner's compare with the tree's tool given as `outran` (491 T15: the actor's call, so its early return is
// tested on its answer).
fn resumed(
    l: &Lane,
    b: &Batch,
    remaining: &[String],
    outran: &dyn Fn(&Lane, &str) -> Result<bool, String>,
) -> Result<(), String> {
    let who = format!(
        "the lane's batch {}, resumed (runner pid {})",
        b.id,
        std::process::id()
    );
    // a red reply after the fix-up's commit owes it again, and the second is squashed, before any attempt (468 T40)
    // a batch `settle` has just written is read again; were none read (a log `lane_log::lines_of` cannot read gives no line), stop:
    // the batch as it was lacks the lines settle wrote, and would run the attempt the re-owed fix-up must wait for (lane-77 f125)
    let Some(b) = fixup::late::fresh(l, b)? else {
        return Ok(());
    };
    let b = &b;
    // an attempt a killed runner left, its end written first, under the tree's lock (477 T646, `orphan`): the step's poll after
    // reads the batch as it then stands
    let me = std::process::id();
    if orphan::orphan(&log::read(l.common), b, me).is_some() {
        let _held = tree_lock::wait(l.common, &who)?;
        if orphan::adopt(l, b, me)? {
            return Ok(());
        }
    }
    if fixup::waits(l, b) || snapshot::review::waits(l.common, b) {
        return Ok(());
    }
    let _held = tree_lock::wait(l.common, &who)?;
    if outran(l, &b.id)? {
        return Ok(());
    }
    // A BATCH WAITING ON DEVELOP (477 T151, `unowned::develop`) runs no attempt: re-checked once develop's tip is past its snapshot
    if unowned::develop::held(b) {
        return unowned::develop::poll(l, b).map(|_| ());
    }
    // A STOP ON A STALE SNAPSHOT develop has since moved past (477 T579, `unowned::past`): ended, its snapshot never run again
    if unowned::past::at_resume(l, b)? {
        return Ok(());
    }
    again(l, b, remaining)
}

// [`resume`]'s run, the lane's tree's lock the caller's: the batch's `remaining` changes found in the pool's log and run.
fn again(l: &Lane, b: &Batch, remaining: &[String]) -> Result<(), String> {
    if snapshot::is_snapshot(b) {
        return snapshot::again(l, b, remaining);
    }
    let pool = log::lines_of(&l.common.join(l7r_base::names::POOL_LOG));
    let changes = kept(&b.id, remaining, &all_hand_ins(l.common), &pool)?;
    run_batch(l, &b.id, &changes)
}

// What a resume of batch `id` runs of its `remaining` changes, found among `all`, every hand-in of the pool's log: each but one a
// later hand-in of its task superseded - which stays where a later change of the batch is built on it (477 T175: it was carried
// ahead of that change, [`batch::chained`]), as the pool's lines `pool` name them.
fn kept(
    id: &str,
    remaining: &[String],
    all: &[HandIn],
    pool: &[Value],
) -> Result<Vec<HandIn>, String> {
    let find = |c: &String| {
        let h = all.iter().find(|h| log::names(&h.commit, c)).cloned();
        h.ok_or_else(|| format!("lane: batch {id}'s change {c} is no hand-in of the pool's log"))
    };
    let changes = remaining.iter().map(find).collect::<Result<Vec<_>, _>>()?;
    let ahead = batch::carried_ahead(&changes, &|c| crate::snapshot::waits::built_on(pool, c));
    let stays = |h: &HandIn| !log::superseded(h, all) || ahead.contains(&h.commit);
    Ok(changes.into_iter().filter(stays).collect())
}

#[cfg(test)]
mod resumed;
#[cfg(test)]
mod tests;
