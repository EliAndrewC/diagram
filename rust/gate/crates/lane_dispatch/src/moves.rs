// THE LANE'S ROUTINE MOVES, MADE BY ITS RUNNER (feature 468 T77). WHY: on 2026-12-02 the coordinating session took 198
// task-notification wakes at 8.6 to 10.1 model calls each, re-reading 430k to 590k tokens a call - cache reads 87-93% of its cost
// (the reviewer notes' fiftieth entry, `specs/449-rust-codebase/port-talk-gm-goal.md`). A move the runner can make from what it reads
// wakes no one; the session is woken only for a decision (an arbiter's ruling, a conflicting carry, a GM question).
//
// MADE HERE, after every step of the runner's loop (`runner::work_cli`), each logged as one `move` line of the lane's log
// (`move`, then the move's own fields), which `make task-time` counts (the measure crate's `task_time/book/lane.rs`, `moves_of`):
// - `moot`: a fix-up whose batch has ended and whose commit is carried, closed as `make repair-moot` closes it
//   (`crate::moot::routine`; 468 T62's case, lane-78's r124) - its done refs parked, so no hand-in's listing names it again.
//
// - `dispatch` and `woke` (468 T78, `crate::dispatch`): at the `lane-dispatch` knob's `runner`, a batch's owed tier review or
//   fix-up check dispatched by the runner itself - a headless `claude -p --agent tier-cycle` its hooks know by the environment
//   marker `L7R_LANE_AGENT` (`l7r_lane::lane_wake::agent`) - its `owed` line written moved, no wake (`dispatch`, logged where the
//   line is written, the snapshot run's `review.rs`); and, swept here, such an agent ended with no reply recorded, its line written
//   again unmoved (`woke`), the session's to dispatch as before.
//
// - `reap` (477 T05, `crate::dispatch::reap`): such an agent, or the runner's fix-up builder, still alive past its grace after its
//   work is done (its reply recorded, its commit arrived or its batch ended) - lane-224's tier review, held open 10 h 46 min by a
//   user-level Stop hook's waiter - sent TERM, then KILL a minute on, each logged; and (477 T09, `dispatch/builder/tier.rs`'s
//   `reap`) the correctness tier's repair builder past its grace after its hand-in answered every task its brief named;
//   and, on the runner's threads beside the step (494 T90, `crate::dispatch::finished`), any builder whose final message stands.
//   There too, by [`ended`]: a builder silent past its bound ended, and a repair builder's end acted on - its fix-up started again
//   or its `owed` line written unmoved (`woke`).
//
// - `run-dispatch`, `run-ended`, `run-refused` and `run-landed` (477 T416, `crate::dispatch::run`): at the `run-dispatch` knob's
//   `runner`, the run list's next task briefed into a freed pool tree and its builder started headless; its end read from its
//   report, waking the session only where the report owes it something; the run list ticked whole on `develop`, then on
//   `origin/main`, said once each. Made by the runner's own threads every poll since 477 T453 (`crate::dispatch::run::with_beside`),
//   not after each step here: a step's gate held the run list for 17 minutes on 2026-12-13.
//
// - `run-dry` (489 T73, `crate::dispatch::run::dry`): a run list with fewer tasks to start than trees free, said once a list;
// - `run-stopped` (494 T49, `crate::dispatch::run::stop`): a run-list builder the session stopped, `make run-stop`, its `reason`;
// - `restart-review`, `restart-verdict`, `restart-override` and `restart-brief` (489 T98, `crate::dispatch::run::restart`): a task
//   stopped past the runner's own restarts read by a fresh reviewer, its verdict, the session's word over it, and the restart made.
//
// NOT MADE HERE: the fix-up's builder brief (the fix-up's `owed` line, with its head start, 468 T60) still wakes the session - a
// builder is a pool tree's agent the coordinator briefs and reads the report of, a further step than a tier-cycle agent (468 T81).

use std::path::{Path, PathBuf};

use serde_json::{json, Value};

use crate::log;

// The lane log's event a move writes.
pub const MOVE: &str = "move";
// The move that closes an ended batch's carried fix-up.
pub const MOOT: &str = "moot";
// The reason the runner's moot line gives.
pub const REASON: &str =
    "its batch has ended and its commit is carried - closed by the lane's runner (468 T77)";

// Every routine move the lane under `common` owes at `now`, made and logged: the `move` lines written. A line that cannot be
// written leaves its move made and unlogged - the moot line of the pool's log stands as its record.
#[must_use]
pub fn sweep(common: &Path, now: &str) -> Vec<Value> {
    let mut made = moots(common, crate::moot::routine(common, REASON, now), now);
    // 477 T115: an owed repair whose change origin/main already holds (r329), closed as make repair-moot closes it
    made.extend(on_main(common, now));
    let env = |k: &str| l7r_base::env::opt(k);
    // 489 T08: validation switched off, no fix-up builder is started - the landing tier dispatches nothing
    if !l7r_lane::validation::off(common) {
        // 477 T751: a fix-up owed under a wind-down, briefed once the hold is lifted
        made.extend(crate::dispatch::builder::wound::rewind(common, &env));
    }
    // 468 T78: a tier-cycle agent the runner started that ended with no reply recorded - its owed line written again, a wake
    made.extend(crate::dispatch::wake(common, now, Path::new("/proc")));
    // 477 T05: an agent the runner started that outlives its work (its reply recorded, its commit arrived or its batch ended) -
    // ended past its grace, the reap logged
    // 477 T416's run-list sweep is not made here since 477 T453: the runner runs it on a thread of its own every poll
    // (`crate::dispatch::run::with_beside`), so a batch step's gate holds no free tree idle; there too what follows a builder's end
    // is made ([`ended`]) and each builder whose final message stands is ended (494 T90, `crate::dispatch::finished`)
    let grace = crate::dispatch::reap::grace(&env);
    made.extend(crate::dispatch::reap::reap(
        common,
        now,
        Path::new("/proc"),
        grace,
    ));
    // 477 T09: a red merge's repair builder the tier's owe started that outlives its hand-in - the same, keyed by its repair
    made.extend(crate::dispatch::builder::tier::reap(
        common,
        now,
        Path::new("/proc"),
        grace,
    ));
    made
}

// WHAT FOLLOWS A REPAIR BUILDER'S END (494 T90), made at `now` by the runner's thread of the ends (`crate::dispatch::run::ends`)
// beside the batch's step, so none waits for a gate (`proc` the `/proc` read, `env` the home, the bound and the programs): the move
// and `owed` lines written. The step restarts the same repairs when reds are appended, so each is acted on under its repair's turn
// (`crate::dispatch::run::one_path`). WHY: lane-611's r644 stood owed and unseen for 16 minutes on 2026-12-19.
#[must_use]
pub fn ended(
    common: &Path,
    env: &dyn Fn(&str) -> Option<String>,
    now: &str,
    proc: &Path,
) -> Vec<Value> {
    use crate::dispatch::{builder, silent};
    // 477 T515: a builder the runner started whose transcript stands silent past its bound - ended, and a fix-up builder so ended
    // started again on its repair (a run-list builder's task is briefed again by `dispatch::run::ended`)
    let home = PathBuf::from(env("HOME").unwrap_or_default());
    let bound = l7r_lane::lane_wake::silent::bound(env);
    let mut made = silent::reap(common, now, proc, &home, bound);
    // 489 T08: validation switched off, no fix-up builder is started again - the landing tier dispatches nothing
    if !l7r_lane::validation::off(common) {
        made.extend(silent::restart_fixups(common, env, proc));
    }
    // 468 T87: a fix-up builder the runner started that ended with nothing handed in - its owed line written again, a wake
    made.extend(builder::wake(common, now, proc));
    // 468 T144: a red merge's repair builder the lane's batch started through the tier's owe, ended with nothing handed in - the
    // same, swept here too, since the tier's runner, which sweeps its own, may have idled out
    made.extend(builder::tier::wake(common, now, proc));
    made
}

// The runner's step `ran` with the routine moves made after it, now (`runner::work_cli`'s step): the step's own result, a move's
// failure never the step's.
//
// # Errors
//
// The step's own.
pub fn after(common: &Path, ran: Result<bool, String>) -> Result<bool, String> {
    let _ = sweep(common, &l7r_gate_core::record::repo::utc_now());
    ran
}

// The reason the lane's moot line gives an owed repair whose change `origin/main` already holds (477 T115).
pub const ON_MAIN_REASON: &str =
    "its change already stands on origin/main - closed by the lane (477 T115)";

// Each moot `closed` logged as one `move` line at `now`: the lines written.
fn moots(common: &Path, closed: Vec<crate::moot::Closed>, now: &str) -> Vec<Value> {
    let mut made = Vec::new();
    for c in closed {
        let fields = json!({"move": MOOT, "repair": c.id, "batch": c.batch, "carried": c.carried, "said": c.said});
        if log::append(common, now, MOVE, &fields).is_ok() {
            made.extend(log::read(common).last().cloned());
        }
    }
    made
}

// The owed repairs of the lane under `common` whose changes `origin/main` already holds, closed moot and logged at `now` (477
// T115, `crate::moot::on_main`).
fn on_main(common: &Path, now: &str) -> Vec<Value> {
    let closed = crate::moot::on_main::held_by_main(common, ON_MAIN_REASON, now);
    moots(common, closed, now)
}

// Before `make builder-next` reads the queue (477 T115): the clone of `cwd`'s owed repairs that `origin/main` already holds closed,
// so it never names one - r329's builder found nothing to do. Nothing outside a repository.
pub fn before_next(cwd: &Path) {
    if let Ok(Some(common)) = crate::git::common_dir(cwd) {
        let _ = on_main(&common, &l7r_gate_core::record::repo::utc_now());
    }
}

#[cfg(test)]
mod tests;
