//! A GATE THE TREE'S LOCK REFUSED IS NO RED (feature 464 T88): a `make done` the runner starts in the lane's tree - inside its `make
//! land`, a bisection's prefix gate, the gate beside a tier review or the review's own gate - is refused before anything runs while
//! another live `make done` owns that tree's gate lock (`l7r_gate_tree::lock`, `GATE REFUSED: a `make done` is already running`).
//! The refusal says nothing of the changes, so it is never read as a red, halved, bisected or ejected: while the lock's holder is
//! alive the runner WAITS it out - one `again` line, `why` `gate`, naming its pid - and the attempt runs again on the same set; where
//! no live holder is left to wait for, the runner STOPS with the batch open, nothing ejected, as at a `make` that could not start.
//! WHY: batch lane-26 attempt 2 (2026-11-30 01:29Z): the restarted runner's `make land` was refused by a killed runner's gate still
//! running in the tree, the refusal was read as a red placed on no change (`red []`) and the batch was bisected on it. 464 T82's wait
//! before the tree is brought closes the killed-runner case at the reset; this reads the refusal wherever it still arrives.

use std::path::{Path, PathBuf};

use serde_json::json;

use super::{git, stopped, Lane};

/// The gate lock's refusal, as `l7r_gate_tree::lock`'s `acquire` words it, at the start of its line.
pub const GATE_REFUSED: &str = "GATE REFUSED: a `make done` is already running";

/// The seconds between two readings of the lock while its holder lives (a GUESS knob: a gate runs for minutes, and one reading of
/// the lock and of `/proc` costs nothing; its audit entry `dev/audits/lane-gate-wait-poll.md`, beside 464 T82's `GATE_POLL_S`).
const GATE_LOCK_POLL_S: u64 = 1;

/// The `why` of the `again` line a waited-out gate writes.
pub const WHY: &str = "gate";

/// The refusal's line in a gate's `output`, where the gate lock refused it.
pub(super) fn refusal(output: &str) -> Option<&str> {
    output
        .lines()
        .map(str::trim)
        .find(|x| x.starts_with(GATE_REFUSED))
}

/// The refused gate of attempt `n` (its file `at`) of batch `id` answered: the live holder of `tree`'s gate lock waited out, its
/// `again` line written, Ok - the caller runs the gate again; with no live holder, the runner stopped with the batch open.
pub(super) fn wait(
    l: &Lane,
    id: &str,
    n: usize,
    tree: &Path,
    line: &str,
    at: &str,
) -> Result<(), String> {
    let dir = PathBuf::from(git(tree, &["rev-parse", "--absolute-git-dir"]).1.trim());
    let Some(pid) = l7r_gate_tree::lock::holder(&dir, Path::new("/proc")) else {
        return stopped(
            l,
            id,
            format!("lane: batch {id}: make done was refused by the lane's tree's gate lock at attempt {n} and no live gate holds it now - no change's red, nothing ejected, the runner stopped, the batch open; make lane-start resumes it ({line}): {at}"),
        );
    };
    l.append(
        "again",
        &json!({"batch": id, "n": n, "why": WHY, "pid": pid, "line": line, "attempt": at}),
    )?;
    while l7r_gate_tree::lock::holder(&dir, Path::new("/proc")).is_some() {
        std::thread::sleep(std::time::Duration::from_secs(GATE_LOCK_POLL_S));
    }
    Ok(())
}
