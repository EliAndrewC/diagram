// A REFUSAL BEFORE THE PUSH THE LANE ANSWERS ITSELF (feature 461 T117): the ledger row's (`land`'s `cheap.rs` `ledger_refusal`,
// asked by `land.rs` after a green gate) is answered by taking `origin/main` again and carrying the set anew, then running it once
// more - an [`Attempt::Again`], which both runners' loops meet as the push failure's first time is met: the next attempt on the tree
// brought to `origin/main`. WHY: batch 461-5 attempt 7 (`l7r-lane/attempts/461-5-7.log`, 2026-11-28) had its gate green and was
// refused only on "review passes with no ledger row" - its owed rows reached main at 12:28:59Z and 12:32:45Z (9a4c49f5ea,
// 264b72951b), after the 12:23:11Z carry - and the halving then ran on it and ejected ff74516187, a change whose rows were present.
// A ledger row is never the lane's to WRITE: `make ledger-owed WRITE=` records where the dispatcher recorded what it did, and the
// hand-in carries its tasks' rows and the landing files an earlier hand-in's owed rows onto `staging` (486 T09, `land`'s
// `rows_filed.rs`), which the check reads; so the lane's answer is the
// recarry, the algorithmically easier route of the line's two.
//
// ONCE A BATCH: an `again` line (`why` `ledger`, the attempt `n`, the refusal's `line` and its `attempt` file) is written before the
// rerun, and a batch whose lines already hold one - this runner's or a resumed batch's earlier runner's - stops as any refusal before
// the push does, its line saying the run was already repeated. Every other refusal before the push (the writer's, `writers.rs`)
// is no answer the lane has: it stops at once, the batch open, as since 461 T109.

use serde_json::json;

use super::{log, Attempt, Lane};

// The ledger row's refusal, as `cheap.rs`'s `ledger_refusal` words it.
pub const LEDGER: &str = "review passes with no ledger row";

// The refusal before the push `line` of attempt `n` (its file `at`) of batch `id`: the ledger row's, the batch's first, run again;
// any other, or the ledger row's met again, the runner stopped with the batch open.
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
            // a waited-out gate's `again` (464 T88, `gate_lock`) is no rerun of the ledger row's, nor the disk floor's (494 T61)
            let others = [super::gate_lock::WHY, super::disk_floor::WHY];
            b.lines
                .iter()
                .any(|x| x["event"] == "again" && !others.iter().any(|w| x["why"] == *w))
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
    super::repeat::answer_by_hand(
        l,
        id,
        n,
        format!("lane: batch {id}: make land refused before the push at attempt {n}, its gate green - no change's red, nothing ejected{rerun} ({line}) - answer it in the clone, then make lane-start resumes the batch: {at}"),
    )
}

// THE CLAIMS ROUND'S STOP AFTER GREEN GATES (477 T239, `land`'s `CLAIMS_STOPPED`): its wait run out, or a refusal waiting cannot
// cure, is the session's to answer, no change's red - so the runner stops with batch `id` open at attempt `n` (its file `at`), its
// `line` (what is owed) and the session's commands said, nothing halved, bisected or ejected. WHY: lane-348 attempt 1 (2026-12-08)
// read its "did not finish in 20 min" as `red in ` and bisected it to 250701bec0, "a flaky red?".
pub(super) fn claims_stopped(
    l: &Lane,
    id: &str,
    n: usize,
    line: &str,
    at: &str,
) -> Result<Attempt, String> {
    super::repeat::answer_by_hand(
        l,
        id,
        n,
        format!("lane: batch {id}: make land's gates ran green at attempt {n}, but its claims round stopped it - no change's red: nothing halved, bisected or ejected ({line}) - the session runs the claims round (make claims-owed names what is owed), then make lane-start resumes the batch: {at}"),
    )
}

// THE GREEN-GATE STAMP STILL REFUSING AFTER GREEN GATES (468 T218, `attribute::STAMP`): its stale `areas` are the lane's own red -
// what the gates it ran left unstamped, no change's - so the runner stops with batch `id` open at attempt `n` (its file `at`),
// nothing halved or ejected. WHY: lane-216 attempt 1 read it as a red the record does not hold, halved, and ejected 068f7e80e9
// as r259, its hooks-test having kept 35 suites across a fix-up with no hooks stamp written.
pub(super) fn stamp_refused(
    l: &Lane,
    id: &str,
    n: usize,
    areas: &[&str],
    at: &str,
) -> Result<Attempt, String> {
    super::repeat::answer_by_hand(
        l,
        id,
        n,
        format!("lane: batch {id}: make land's gates ran green, but the green-gate stamp still refused at attempt {n} - the lane's own red, no change's: nothing halved or ejected ({}) - stamp it in the clone (the gate it names, or its fix), then make lane-start resumes the batch: {at}", areas.join("; ")),
    )
}
