//! A REFUSAL BEFORE THE TICKS THE LANE ANSWERS ITSELF (feature 461 T117): the ledger row's (`land`'s `cheap.rs` `ledger_refusal`,
//! asked by `land.rs` after a green gate) is answered by taking `origin/main` again and carrying the set anew, then running it once
//! more - an [`Attempt::Again`], which both runners' loops meet as the push failure's first time is met: the next attempt on the tree
//! brought to `origin/main`. WHY: batch 461-5 attempt 7 (`l7r-lane/attempts/461-5-7.log`, 2026-11-28) had its gate green and was
//! refused only on "review passes with no ledger row" - its owed rows reached main at 12:28:59Z and 12:32:45Z (9a4c49f5ea,
//! 264b72951b), after the 12:23:11Z carry - and the halving then ran on it and ejected ff74516187, a change whose rows were present.
//! A ledger row is never the lane's to WRITE: `make ledger-owed WRITE=` records where the dispatcher recorded what it did, and the
//! landing's own write (`write_ledger`) has already taken every pass the landing can tie to its tasks; so the lane's answer is the
//! recarry, the algorithmically easier route of the line's two.
//!
//! ONCE A BATCH: an `again` line (`why` `ledger`, the attempt `n`, the refusal's `line` and its `attempt` file) is written before the
//! rerun, and a batch whose lines already hold one - this runner's or a resumed batch's earlier runner's - stops as any refusal before
//! the ticks does, its line saying the run was already repeated. Every other refusal before the ticks (the writer's, `writers.rs`)
//! is no answer the lane has: it stops at once, the batch open, as since 461 T109.

use serde_json::json;

use super::{log, stopped, Attempt, Lane};

/// The ledger row's refusal, as `cheap.rs`'s `ledger_refusal` words it.
pub const LEDGER: &str = "review passes with no ledger row";

/// The refusal before the ticks `line` of attempt `n` (its file `at`) of batch `id`: the ledger row's, the batch's first, run again;
/// any other, or the ledger row's met again, the runner stopped with the batch open.
pub(super) fn before_ticks(
    l: &Lane,
    id: &str,
    n: usize,
    line: &str,
    at: &str,
) -> Result<Attempt, String> {
    let ran = log::batches(&log::read(l.common))
        .into_iter()
        .rev()
        .find(|b| b.id == id)
        .is_some_and(|b| {
            // a waited-out gate's `again` (464 T88, `gate_lock`) is no rerun of the ledger row's
            b.lines
                .iter()
                .any(|x| x["event"] == "again" && x["why"] != super::gate_lock::WHY)
        });
    if line.contains(LEDGER) && !ran {
        l.append(
            "again",
            &json!({"batch": id, "n": n, "why": "ledger", "line": line, "attempt": at}),
        )?;
        return Ok(Attempt::Again);
    }
    let rerun = if ran {
        ", the batch already run again once on origin/main taken anew (461 T117)"
    } else {
        ""
    };
    stopped(
        l,
        id,
        format!("lane: batch {id}: make land refused before the ticks at attempt {n}, its gate green - no change's red, nothing ejected{rerun} ({line}) - answer it in the clone, then make lane-start resumes the batch: {at}"),
    )
}
