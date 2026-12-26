// THE LANE'S ROUTINE MOVES, MADE BY ITS RUNNER. Waking the coordinating session is dear: each wake re-reads its whole context over
// several model calls. So a move the runner can make from what it reads wakes no one, and the session is woken only for a decision (an
// arbiter's ruling, a conflicting carry, a question for the GM).
//
// Each move is logged as one `move` line of the lane's log (`move`, then the move's own fields), which `make task-time` counts (the
// measure crate's `task_time/book/lane.rs`, `moves_of`).
//
// Made here, after every step of the runner's loop (`lane_runner::runner::work_cli`):
// - `moot`: a fix-up whose batch has ended and whose commit is carried, closed as `make repair-moot` closes it
//   (`crate::moot::routine`), its done refs parked, so no hand-in's listing names it again; and an owed repair whose change
//   `origin/main` already holds (`crate::moot::on_main`).
// - `woke` (`crate::dispatch`): a tier-cycle agent the runner dispatched that ended with no reply recorded. Its `owed` line is written
//   again unmoved, so the dispatch is the session's. The dispatch itself, `dispatch`, is logged where the `owed` line is written (the
//   snapshot run's `review.rs`): at the `lane-dispatch` knob's `runner`, a batch's owed tier review or fix-up check goes to a headless
//   `claude -p --agent tier-cycle`, which its hooks know by the environment marker `L7R_LANE_AGENT` (`l7r_lane::lane_wake::agent`).
// - `reap` (`crate::dispatch::reap`): such an agent, or the runner's fix-up builder, still alive past its grace after its work is done,
//   as when a Stop hook's waiter holds it open for hours. Its work is done once its reply is recorded, its commit has arrived, its run
//   has ended, or its batch has ended (and, for a fix-up builder, its repair is answered too). It is sent TERM, then KILL a minute on,
//   each logged. The correctness tier's repair builder is ended the same way once its hand-in has answered every task its brief named
//   (`dispatch/builder/tier.rs`'s `reap`).
//
// Made on a runner's own threads beside the step, so that none waits for a gate. The runner that starts the pool's builders, promotion's
// at the `staged` base (`l7r_lane::lane_wake::in_promotion`), makes these:
// - what follows a builder's end ([`ended`]): a builder silent past its bound is ended, and the end of a red promotion's repair builder
//   is acted on, its `owed` line written unmoved (`woke`). Any builder whose final message stands is ended too
//   (`crate::dispatch::finished`).
// - `run-dispatch`, `run-ended`, `run-refused` and `run-landed` (`crate::dispatch::run`), every poll: at the `run-dispatch` knob's
//   `runner`, the run list's next task is briefed into a freed pool tree and its builder started headless; its end is read from its
//   report, waking the session only where the report owes it something; and the run list is ticked whole on `develop`, then on
//   `origin/main`, said once each.
// - `run-dry` (`crate::dispatch::run::dry`): a run list with fewer tasks to start than trees free, said once a list.
// - `restart-review`, `restart-verdict` and `restart-brief` (`crate::dispatch::run::restart`): a task stopped past the runner's own
//   restarts read by a fresh reviewer, its verdict, and the restart made.
// - `misses-asked` and `misses-closed` (`crate::dispatch::run::misses`): the one helper a day that answers the GM's corrections started, and
//   its day closed.
// - `complaint-asked` and `complaint-ticked` (`crate::dispatch::run::complaints`): an agent started on a complaint of the GM's whose step it
//   is, and the hour's `make complaint-tick`.
// - `pace-looked`, `pace-asked` and `pace-closed` (`crate::dispatch::run::pace`): the four-hourly look at finished tasks started, its reader
//   started, and that reader's answers taken.
//
// The lane's own runner makes what follows the end of its batch's fix-up builder ([`fixups`]) at every base: the fix-up started again,
// or its `owed` line written unmoved. Validation being held or switched off holds that and no other builder.
//
// Made on the session's word: `run-stopped` (`crate::dispatch::run::stop`), a run-list builder stopped by `make run-stop`, with its
// `reason`; and `restart-override`, the session's word over a restart's verdict.
//
// NOT MADE HERE: the brief of a batch's fix-up builder still wakes the session, by the fix-up's `owed` line, where the runner does not
// start that builder itself.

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
    // An owed repair whose change origin/main already holds, closed as `make repair-moot` closes it.
    made.extend(on_main(common, now));
    let env = |k: &str| l7r_text::env::opt(k);
    // With validation switched off the landing tier dispatches nothing, so no fix-up builder is started.
    // PROCESS: VALIDATION_STOPS_APART.landing_tier_stopped
    if !l7r_lane::validation::off(common) {
        // A fix-up that came owed under a wind-down, briefed once the hold is lifted.
        made.extend(crate::dispatch::builder::wound::rewind(common, &env));
    }
    // A tier-cycle agent the runner started that ended with no reply recorded: its owed line written again, a wake.
    made.extend(crate::dispatch::wake(common, now, &crate::dispatch::proc()));
    // An agent the runner started that outlives its work, ended past its grace, the reap logged. The run list's sweep is not made here:
    // the runner runs it on a thread of its own every poll (`crate::dispatch::run::with_beside`), so that a batch step's gate leaves no
    // free tree idle. What follows a builder's end ([`ended`]) and the end of a builder whose final message stands
    // (`crate::dispatch::finished`) are made there too.
    let grace = crate::dispatch::reap::grace(&env);
    made.extend(crate::dispatch::reap::reap(
        common,
        now,
        &crate::dispatch::proc(),
        grace,
    ));
    // A red merge's repair builder that outlives its hand-in: the same, keyed by its repair.
    made.extend(crate::dispatch::builder::tier::reap(
        common,
        now,
        &crate::dispatch::proc(),
        grace,
    ));
    made
}

// WHAT FOLLOWS A BUILDER'S END, made at `now` by the thread of the ends (`crate::dispatch::run::ends`) beside the runner's step, or a
// repair would stand owed and unseen for as long as a gate runs (`proc` is the `/proc` read; `env` gives the home and the bound).
// Returns the move and `owed` lines written. What follows a batch's fix-up builder is [`fixups`]'.
#[must_use]
pub fn ended(
    common: &Path,
    env: &dyn Fn(&str) -> Option<String>,
    now: &str,
    proc: &Path,
) -> Vec<Value> {
    use crate::dispatch::{builder, silent};
    // A builder a runner started whose transcript stands silent past its bound is ended (a run-list builder's task is then briefed
    // again by `dispatch::run::ended`, a fix-up's by [`fixups`]).
    let home = PathBuf::from(env("HOME").unwrap_or_default());
    let bound = l7r_lane::lane_wake::silent::bound(env);
    let mut made = silent::reap(common, now, proc, &home, bound);
    // A red merge's repair builder that ended with nothing handed in, one the lane's batch started through the tier's owe too: its
    // owed line written again, a wake. The tier's runner sweeps its own after each step, which can be a whole check away.
    // One a light builder gave back is started again in a Rust tree instead, waking no one.
    made.extend(builder::tier::to_rust(common, env, now, proc));
    made.extend(builder::tier::wake(common, now, proc));
    made
}

// WHAT FOLLOWS THE END OF A BATCH'S FIX-UP BUILDER, made at `now` by the lane's own runner, as [`ended`] is by the one that starts the
// pool's builders: one ended for its silence, or a light one that gave its repair back, is started again on it, and one that ended with nothing handed in has its owed line
// written again, a wake. The step restarts the same repairs when reds are appended, so each is acted on under its repair's turn
// (`crate::dispatch::run::one_path`).
#[must_use]
pub fn fixups(
    common: &Path,
    env: &dyn Fn(&str) -> Option<String>,
    now: &str,
    proc: &Path,
) -> Vec<Value> {
    use crate::dispatch::{builder, silent};
    // With validation switched off the landing tier dispatches nothing, so no fix-up builder is started again.
    // PROCESS: VALIDATION_STOPS_APART.landing_tier_stopped
    let mut made = if l7r_lane::validation::off(common) {
        Vec::new()
    } else {
        silent::restart_fixups(common, env, now, proc)
    };
    made.extend(builder::wake(common, now, proc));
    made
}

// The runner's step `ran` with the routine moves made after it, now (the step of `lane_runner::runner::work_cli`): the step's own
// result, a move's failure never the step's.
//
// # Errors
//
// The step's own.
pub fn after(common: &Path, ran: Result<bool, String>) -> Result<bool, String> {
    let _ = sweep(common, &l7r_gate_core::record::repo::utc_now());
    ran
}

// The reason the lane's moot line gives an owed repair whose change `origin/main` already holds.
pub const ON_MAIN_REASON: &str =
    "its change already stands on origin/main - closed by the lane (477 T115)";

// Each moot `closed` logged as one `move` line at `now`: the lines written.
fn moots(common: &Path, closed: Vec<crate::moot::Closed>, now: &str) -> Vec<Value> {
    let mut made = Vec::new();
    for c in closed {
        let fields = json!({"move": MOOT, "repair": c.id, "batch": c.batch, "carried": c.carried, "said": c.said});
        made.extend(log::written(common, now, MOVE, &fields));
    }
    made
}

// The owed repairs of the lane under `common` whose changes `origin/main` already holds, closed moot and logged at `now`
// (`crate::moot::on_main`).
fn on_main(common: &Path, now: &str) -> Vec<Value> {
    let closed = crate::moot::on_main::held_by_main(common, ON_MAIN_REASON, now);
    moots(common, closed, now)
}

// Before `make builder-next` reads the queue: the owed repairs of `cwd`'s clone that `origin/main` already holds are closed, so it
// never names one whose builder would find nothing to do. Whether it closed one, which writes to both logs, so that a reading of them made
// before is stale. Nothing outside a repository.
#[must_use]
pub fn before_next(cwd: &Path) -> bool {
    let Ok(Some(common)) = crate::git::common_dir(cwd) else {
        return false;
    };
    let now = l7r_gate_core::record::repo::utc_now();
    let closed = crate::moot::on_main::held_by_main(&common, ON_MAIN_REASON, &now);
    let wrote = !closed.is_empty();
    let _ = moots(&common, closed, &now);
    wrote
}

#[cfg(test)]
mod tests;
