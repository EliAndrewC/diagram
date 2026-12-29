// The stops that meet a batch after its gate has run green. None is a change's red, so nothing is halved or ejected for them.
//
// One of them the lane answers itself: the ledger row's refusal before the push (`ledger_refusal` in
// `rust/gate/crates/land_run/src/cheap.rs`). The owed rows often reach main while the gate runs, after the set was carried. So
// `origin/main` is taken again, the set is carried anew and run once more ([`Attempt::Again`]), as after a first failed push. The
// lane never writes a row itself: `make ledger-owed WRITE=` records where the dispatcher recorded what it did, which only the
// dispatcher knows.
//
// It does so once a batch. An `again` line (`why` `ledger`, the attempt `n`, the refusal's `line` and its `attempt` file) is
// written before the rerun. A batch whose lines already hold one, whichever runner wrote it, stops as at any other refusal before
// the push, its line saying that the run was already repeated. To any other such refusal (a writer's, `writers.rs` in the same
// crate) the lane has no answer: it stops at once, the batch open.

use serde_json::json;

use super::{log, Attempt, Lane};

// The ledger row's refusal, as `cheap.rs`'s `ledger_refusal` words it.
pub const LEDGER: &str = "review passes with no ledger row";

// The refusal before the push `line` of attempt `n` (its file `at`) of batch `id`: the ledger row's, the batch's first, run again;
// any other, or the ledger row's met again, the runner stopped with the batch open.
pub fn before_ticks(l: &Lane, id: &str, n: usize, line: &str, at: &str) -> Result<Attempt, String> {
    let ran = log::batches(&log::read(l.common))
        .into_iter()
        .rev()
        .find(|b| b.id == id)
        .is_some_and(|b| {
            // an `again` written for a waited-out gate, for freed disk space or for a drive that went away is no rerun for the ledger row
            let others = [
                super::gate_lock::WHY,
                super::disk_floor::WHY,
                super::attempt::DRIVE,
            ];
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

// The claims round's stop after green gates (`CLAIMS_STOPPED` in `rust/gate/crates/land_run`): its wait ran out, or it met a
// refusal that waiting cannot cure. Both are the session's to answer and no change's red. So the runner stops with batch `id` open
// at attempt `n` (its file `at`), and says its `line` (what is owed) and the session's commands. Read as a red, it would have the
// batch bisected and a sound change blamed.
// PROCESS: FOREIGN_RED_EJECTS_NOTHING.stop_after_green_is_no_red
pub fn claims_stopped(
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

// The green-gate stamp still refusing after green gates (`attribute::STAMP`). Its stale `areas` are what the gates it ran left
// unstamped, which is the lane's own red and no change's. So the runner stops with batch `id` open at attempt `n` (its file `at`).
// Read as a red that the record cannot place, it would have the batch halved and a sound change ejected.
// PROCESS: FOREIGN_RED_EJECTS_NOTHING.stop_after_green_is_no_red
pub fn stamp_refused(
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
