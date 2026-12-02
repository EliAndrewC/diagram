//! THE LANE'S ROUTINE MOVES, MADE BY ITS RUNNER (feature 468 T77). WHY: on 2026-12-02 the coordinating session took 198
//! task-notification wakes at 8.6 to 10.1 model calls each, re-reading 430k to 590k tokens a call - cache reads 87-93% of its cost
//! (the reviewer notes' fiftieth entry, `specs/449-rust-codebase/port-talk-gm-goal.md`). A move the runner can make from what it reads
//! wakes no one; the session is woken only for a decision (an arbiter's ruling, a conflicting carry, a GM question).
//!
//! MADE HERE, after every step of the runner's loop (`runner::work_cli`), each logged as one `move` line of the lane's log
//! (`move`, then the move's own fields), which `make task-time` counts (the measure crate's `task_time/book/lane.rs`, `moves_of`):
//! - `moot`: a fix-up whose batch has ended and whose commit is carried, closed as `make repair-moot` closes it
//!   (`crate::moot::routine`; 468 T62's case, lane-78's r124) - its done refs parked, so no hand-in's listing names it again.
//!
//! NOT MADE HERE - THE GAP (filed as 468 T78): the runner cannot yet DISPATCH AN AGENT. It could start a headless `claude -p
//! --agent tier-cycle` (the pages runner starts `claude -p` sessions), but every hook reads a top-level session in the clone as the
//! coordinator: the prompt hook (`clone_sync_hooks.rs`) takes the lane's unread lines (`lane_wake::take_unread`) at the headless
//! session's first prompt, so the coordinator would never see them, and the pool-idle Stop guard holds that session's Stop over a
//! free pool tree, an owed dispatch or the heartbeat. So the tier review's dispatch and the fix-up's brief (with its head start, 468
//! T60) still wake the session, by their `owed` lines, until a headless session the runner starts has an identity those hooks read.

use std::path::Path;

use serde_json::{json, Value};

use crate::log;

/// The lane log's event a move writes.
pub const MOVE: &str = "move";
/// The move that closes an ended batch's carried fix-up.
pub const MOOT: &str = "moot";
/// The reason the runner's moot line gives.
pub const REASON: &str =
    "its batch has ended and its commit is carried - closed by the lane's runner (468 T77)";

/// Every routine move the lane under `common` owes at `now`, made and logged: the `move` lines written. A line that cannot be
/// written leaves its move made and unlogged - the moot line of the pool's log stands as its record.
#[must_use]
pub fn sweep(common: &Path, now: &str) -> Vec<Value> {
    let mut made = Vec::new();
    for c in crate::moot::routine(common, REASON, now) {
        let fields = json!({"move": MOOT, "repair": c.id, "batch": c.batch, "carried": c.carried, "said": c.said});
        if log::append(common, now, MOVE, &fields).is_ok() {
            made.extend(log::read(common).pop());
        }
    }
    made
}

/// The runner's step `ran` with the routine moves made after it, now (`runner::work_cli`'s step): the step's own result, a move's
/// failure never the step's.
///
/// # Errors
///
/// The step's own.
pub fn after(common: &Path, ran: Result<bool, String>) -> Result<bool, String> {
    let _ = sweep(common, &l7r_gate_core::record::repo::utc_now());
    ran
}

#[cfg(test)]
mod tests;
