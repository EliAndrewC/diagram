// A GATE THE DISK FLOOR REFUSED IS NO RED (feature 477 T664 repair r604): `make land` (and the `make done` inside it) is refused
// before anything runs where the build cache's disk has less free than its floor (the guard's `scratch_sweep_hooks/disk.rs`,
// `REFUSED: <n> GB free on the build cache's disk, below the <m> GB floor`). The refusal says nothing of the changes, so it is
// never read as a red, halved, bisected or ejected: the runner STOPS with the batch open, nothing ejected, as at a gate lock with no
// live holder (`gate_lock.rs`), and its owed line names the refusal - freeing the disk is the session's (make cache-clean), and
// `make lane-start` resumes the batch. WHY: batch lane-569 (2026-12-17 15:07Z to 15:20Z) read four such refusals as reds placed on
// no change (`red []`), halved its 24 changes on them down to 477 T664's 93e0d72ace and ejected it as r604, a change no gate judged.
//
// EVERY GATE THE RUNNER RUNS (477 T755) reads it so: the landing (`attempt.rs`), a bisection's prefix or base gated alone
// (`lane_tier/src/snapshot/red.rs`'s `gate`), the gate alone (`snapshot/alone.rs`, which would file a red repair on it) and a reviewed batch's
// gated attempt (`lane_tier/src/snapshot/review.rs`) stop as above; the gate beside a tier review is dropped, as a gate-lock refusal is there.

//
// THE TOOL FREES WHAT IT CAN FIRST (494 T61, [`freed`]): the builder pool's free clean trees past the builder count are dropped with
// their build caches (the task crate's `builder_tree/shed.rs`) and the gate asks the floor again; each pass drops a tree or stops.
// WHY: batch lane-604 (2026-12-19 05:5xZ) stopped at 14.0 GB free with 55 GB in the caches of b7, b8 and b9, free and clean.

use std::path::PathBuf;

use serde_json::json;

use super::{stopped, Lane};

// The `why` of the `again` line a gate run again on freed space writes.
pub const WHY: &str = "floor";

// The words of the floor's refusal its line holds, as `scratch_sweep_hooks/disk.rs`'s `refusal` words it.
pub const FLOOR_REFUSED: &str = "free on the build cache's disk, below the";

// The refusal's line in a gate's `output`, where the disk floor refused it.
pub(super) fn refusal(output: &str) -> Option<&str> {
    output
        .lines()
        .map(str::trim)
        .find(|x| x.starts_with("REFUSED: ") && x.contains(FLOOR_REFUSED))
}

// The refused gate of attempt `n` (its file `at`) of batch `id` answered: the free clean trees past the builder count dropped, its
// `again` line naming them, Ok - the caller runs the gate again; with none to drop, the runner stopped with the batch open, the
// refusal's `line` named.
pub(super) fn freed(l: &Lane, id: &str, n: usize, line: &str, at: &str) -> Result<(), String> {
    let gone = l7r_gate_task_tree::builder_tree::shed::for_floor(&l.coordinator_tree(), l.env);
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
