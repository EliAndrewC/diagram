// The batch step. Where no batch is open, one is formed ([`form`]) and run, by the run `karo_gate_lane_batch::run` holds or as the
// snapshot that carries `develop` to main ([`snapshot`]); a killed or stopped runner's open batch is resumed ([`resume`]). Every
// item and module of that run is read here as its own (the glob below), so the modules here name it as if they were its children
// (`super::Lane`, `crate::run::seam`).

use karo_gate_lane_batch::run::sets::run_batch;
#[cfg_attr(
    not(test),
    expect(
        clippy::wildcard_imports,
        reason = "every item and module of that run is read here as its own, the tests' too"
    )
)]
use karo_gate_lane_batch::run::*;
use karo_lane::lane_log::built::{self, bases::Bases};
use karo_lane::lane_log::tail::Rows;

use crate::ask::{in_tree, ATTEMPTS};
use crate::attribute::Change;
use crate::lines::landed_line;
use crate::log::{self, Batch, HandIn};
use crate::{batch, tree_lock};

pub mod fixup_poll;
mod form;
pub mod snapshot;
// the hold-out and the claims' hold are public for the lane's flow tests, which drive them in a world of their own
use form::form;
pub use snapshot::{claims_held, hold_out, HeldOut};

// Where no batch is open: a batch formed, its `batch` line written and the batch run; true where one ran.
//
// The lock of the lane's tree ([`crate::tree_lock`]) is tried first, not waited for. Where a hand landing holds the tree, the whole
// step is put off to the next poll (false), so that no `batch` line sits open meanwhile and the tree is not moved under that
// landing. Once held, the lock names the batch it is held for, which a waiting hand landing reads out.
//
// # Errors
//
// The run's own (the module's doc), a line that could not be written, or the lock's file that cannot be opened.
pub fn step(l: &Lane) -> Result<bool, String> {
    // With validation switched off no batch is formed, run or resumed, and no fix-up's commit or tier review's reply is taken; an
    // open batch stays parked as it stands until a step after the switch is `on` again. No `declines` line is written either: its
    // `owed` line would wake the session over a deliberate stop.
    // PROCESS: VALIDATION_STOPS_APART.landing_tier_stopped
    if karo_lane::validation::off(l.common) {
        return Ok(false);
    }
    // whether the runner is the build the tools' ref names is asked as the step begins, before anything can move that ref
    let mut asked = Asked {
        current: bring::current(l),
        declined: None,
    };
    let ran = form(l, &mut asked)?;
    declines::after(l, asked.declined.as_deref())?;
    // the logs parsed in this step are freed by now: their pages are given back, or a runner that polls for days would keep them
    karo_os::arena::trim();
    Ok(ran)
}

// What a step reads once and its callees share: whether the runner was the build the tools' ref names as the step began, and why
// the step formed no batch with hand-ins waiting, where it did not.
pub struct Asked {
    pub current: bool,
    pub declined: Option<String>,
}

impl Asked {
    pub fn decline(&mut self, why: impl Into<String>) {
        self.declined = Some(why.into());
    }
}

// The reason a step gives where the runner's build is behind the lane's tree's tool.
pub const MOVED: &str = "the runner's build is behind the lane's tree's tool - it starts again on that build (461 T153)";

// The open batch `b` of a killed or stopped runner taken up again: its `remaining` changes run as a new attempt, on the tree
// brought to `origin/main` again. The lock of the lane's tree is waited for here, not tried as [`step`] does, because the batch is
// open already and no other can form until it ends.
//
// In a batch that is no snapshot, a change that a later hand-in of its task superseded (`log::superseded`) is dropped, unless a
// later change of the batch is built on it: that hand-in is the fix that answers the stop, and the next batch takes it. Run again,
// the old change would only fail again. A batch left with no change ends with its `landed` line, nothing landed.
//
// # Errors
//
// A remaining change no hand-in of the pool's log names, the run's own, or the lock's file that cannot be opened.
pub fn resume(l: &Lane, b: &Batch, remaining: &[String]) -> Result<(), String> {
    resumed(l, b, remaining, &|l, id| outrun(l, id, false))
}

// [`resume`], the comparison of the runner's build with the tree's tool given as `outran`, so that a test can answer it.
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
    // A red reply after the fix-up's commit asks for the fix-up again before any attempt. Where that wrote lines, the batch is read
    // again. Where it cannot be read (a log that cannot be read gives no line), the resume stops here: the batch as it was lacks
    // those lines, and would run the very attempt that must wait for the new fix-up.
    let Some(b) = fixup::late::fresh(l, b)? else {
        return Ok(());
    };
    let b = &b;
    // the end of an attempt a killed runner left is written first, under the tree's lock; the step's next poll reads the batch as
    // it then stands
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
    // a batch waiting on develop runs no attempt: it is checked again once develop's tip is past its snapshot
    if unowned::develop::held(b) {
        return unowned::develop::poll(l, b).map(|_| ());
    }
    // a batch stopped on a snapshot that develop has since moved past is ended, and that snapshot is not run again
    if unowned::past::at_resume(l, b)? {
        return Ok(());
    }
    again(l, b, remaining)
}

// [`resume`]'s run, under the caller's lock of the lane's tree: the batch's `remaining` changes found in the pool's log and run.
fn again(l: &Lane, b: &Batch, remaining: &[String]) -> Result<(), String> {
    if snapshot::is_snapshot(b) {
        return snapshot::again(l, b, remaining);
    }
    let pool = log::pool(l.common);
    let apart = built::rows(l.common);
    let asked: Vec<&str> = remaining.iter().map(String::as_str).collect();
    let bases = Bases::read(l.common, &pool, remaining, &asked)?;
    let all = all_hand_ins(l.common);
    let changes = kept(&b.id, remaining, &all, (&pool, &apart, &bases))?;
    run_batch(l, &b.id, &changes)
}

// What a resume of batch `id` runs of its `remaining` changes, found among `all`, every hand-in of the pool's log. A change that a
// later hand-in of its task superseded is left out, unless a later change of the batch is built on it, as the pool's lines `pool`
// the lists set apart from them (`apart`) and the bases they name (`bases`) say: that one cannot be carried without it ([`batch::chained`]).
fn kept(
    id: &str,
    remaining: &[String],
    all: &[HandIn],
    (pool, apart, bases): (&Rows, &Rows, &Bases),
) -> Result<Vec<HandIn>, String> {
    let find = |c: &String| {
        let h = all.iter().find(|h| log::names(&h.commit, c)).cloned();
        h.ok_or_else(|| format!("lane: batch {id}'s change {c} is no hand-in of the pool's log"))
    };
    let changes = remaining.iter().map(find).collect::<Result<Vec<_>, _>>()?;
    let ahead = batch::carried_ahead(&changes, &|c| built::built_on(pool, apart, bases, c));
    let stays = |h: &HandIn| !log::superseded(h, all) || ahead.contains(&h.commit);
    Ok(changes.into_iter().filter(stays).collect())
}

#[cfg(test)]
mod described;
#[cfg(test)]
mod ground;
#[cfg(test)]
mod resumed;
#[cfg(test)]
mod tests;
