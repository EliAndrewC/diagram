// A gate that the disk floor refused is no red. `make land`, and the `make done` inside it, is refused before anything runs where
// the build cache's disk has less free than its floor (the guard's `scratch_sweep_hooks/disk.rs`). The refusal says nothing about
// the changes: read as a red, it would be placed on no change, halve the batch and at last eject a change that no gate had judged.
// So the runner stops with the batch open and nothing ejected, as it does at a gate lock with no live holder (`gate_lock.rs`). Its
// `owed` line names the refusal: freeing the disk is the session's (`make cache-clean`), and `make lane-start` resumes the batch.
//
// Every gate the runner runs reads the refusal so: the landing (`attempt.rs`), a bisection's prefix or base gated alone, the gate
// alone, which would otherwise file a repair on it, and a reviewed batch's gated attempt (`red/bisect/gate.rs`, `alone.rs` and
// `review/gate.rs` in `lane_snapshot/src/run/snapshot/`). The gate beside a tier review is dropped instead, as it is for a refusal
// of the gate lock.

// Before it stops, the runner frees what it can ([`freed`]), since the space is often held by trees nobody uses: the builder pool's
// free clean trees past the builder count are dropped with their build caches (the task crate's `builder_tree/shed.rs`) and the
// gate asks the floor again. Each pass drops a tree or stops, so it ends.

use std::path::PathBuf;

use serde_json::json;

use super::{stopped, Lane};

// The `why` of the `again` line a gate run again on freed space writes.
pub const WHY: &str = "floor";

// The words of the floor's refusal its line holds, as `scratch_sweep_hooks/disk.rs`'s `refusal` words it.
pub const FLOOR_REFUSED: &str = "free on the build cache's disk, below the";

// The refusal's line in a gate's `output`, where the disk floor refused it.
// PROCESS: FOREIGN_RED_EJECTS_NOTHING.unrun_gate_is_no_red
pub fn refusal(output: &str) -> Option<&str> {
    output
        .lines()
        .map(str::trim)
        .find(|x| x.starts_with("REFUSED: ") && x.contains(FLOOR_REFUSED))
}

// Answers the refused gate of attempt `n` (its file `at`) of batch `id`. Where free clean trees past the builder count were
// dropped, an `again` line names them and the answer is Ok: the caller runs the gate again. With none to drop, the runner stops
// with the batch open, naming the refusal's `line`.
// PROCESS: GATE_ASKS_FREE_DISK.runner_frees_or_stops
pub fn freed(l: &Lane, id: &str, n: usize, line: &str, at: &str) -> Result<(), String> {
    let gone = karo_gate_task_tree::builder_tree::shed::for_floor(&l.coordinator_tree(), l.env);
    on(l, id, (n, line, at), &gone)
}

// [`freed`], `gone` the trees dropped.
fn on(
    l: &Lane,
    id: &str,
    (n, line, at): (usize, &str, &str),
    gone: &[PathBuf],
) -> Result<(), String> {
    if !gone.is_empty() {
        return l.append(
            "again",
            &json!({"batch": id, "n": n, "why": WHY, "dropped": gone, "line": line, "attempt": at}),
        );
    }
    stopped(
        l,
        id,
        format!("lane: batch {id}: make land was refused by the build cache's disk floor at attempt {n} - no change's red, nothing ejected, no free tree past the builder count left to drop, the runner stopped, the batch open; free space (make cache-clean), then make lane-start resumes it ({line}): {at}"),
    )
}

#[cfg(test)]
mod tests;
