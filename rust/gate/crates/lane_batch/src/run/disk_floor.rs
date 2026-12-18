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

use super::{stopped, Lane};

// The words of the floor's refusal its line holds, as `scratch_sweep_hooks/disk.rs`'s `refusal` words it.
pub const FLOOR_REFUSED: &str = "free on the build cache's disk, below the";

// The refusal's line in a gate's `output`, where the disk floor refused it.
pub(super) fn refusal(output: &str) -> Option<&str> {
    output
        .lines()
        .map(str::trim)
        .find(|x| x.starts_with("REFUSED: ") && x.contains(FLOOR_REFUSED))
}

// The refused gate of attempt `n` (its file `at`) of batch `id`: the runner stopped with the batch open, the refusal's `line` named.
pub(super) fn stop<T>(l: &Lane, id: &str, n: usize, line: &str, at: &str) -> Result<T, String> {
    stopped(
        l,
        id,
        format!("lane: batch {id}: make land was refused by the build cache's disk floor at attempt {n} - no change's red, nothing ejected, the runner stopped, the batch open; free space (make cache-clean), then make lane-start resumes it ({line}): {at}"),
    )
}
