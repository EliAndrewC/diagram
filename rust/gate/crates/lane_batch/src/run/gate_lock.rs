// A GATE THE TREE'S LOCK REFUSED IS NO RED (feature 464 T88): a `make done` the runner starts in the lane's tree - inside its `make
// land`, a bisection's prefix gate, the gate beside a tier review or the review's own gate - is refused before anything runs while
// another live `make done` owns that tree's gate lock (`l7r_gate_tree::lock`, `GATE REFUSED: a `make done` is already running`).
// The refusal says nothing of the changes, so it is never read as a red, halved, bisected or ejected: while the lock's holder is
// alive the runner WAITS it out - one `again` line, `why` `gate`, naming its pid - and the attempt runs again on the same set; where
// no live holder is left to wait for, the runner STOPS with the batch open, nothing ejected, as at a `make` that could not start.
// WHY: batch lane-26 attempt 2 (2026-11-30 01:29Z): the restarted runner's `make land` was refused by a killed runner's gate still
// running in the tree, the refusal was read as a red placed on no change (`red []`) and the batch was bisected on it. 464 T82's wait
// before the tree is brought closes the killed-runner case at the reset; this reads the refusal wherever it still arrives.

use std::path::{Path, PathBuf};

use serde_json::json;

use super::{git, stopped, Lane};

// The gate lock's refusal, as `l7r_gate_tree::lock`'s `acquire` words it, at the start of its line.
pub const GATE_REFUSED: &str = "GATE REFUSED: a `make done` is already running";

// The seconds between two readings of the lock while its holder lives (a GUESS knob: a gate runs for minutes, and one reading of
// the lock and of `/proc` costs nothing; its audit entry `docs/process/audits/lane-gate-wait-poll.md`, beside 464 T82's `GATE_POLL_S`).
// PROCESS: GUESS
const GATE_LOCK_POLL_S: f64 = 1.0;

// The seconds git is asked again for a tree's git dir before the runner says it could not answer (a GUESS knob: a git that fails
// under load answers on the next try, measured in 462 T637; a minute of a stopped runner costs more than thirty seconds of asking).
pub(super) const GIT_DIR_WAIT_S: f64 = 30.0;

// The `why` of the `again` line a waited-out gate writes.
pub const WHY: &str = "gate";

// The refusal's line in a gate's `output`, where the gate lock refused it.
pub(super) fn refusal(output: &str) -> Option<&str> {
    output
        .lines()
        .map(str::trim)
        .find(|x| x.starts_with(GATE_REFUSED))
}

// The refused gate of attempt `n` (its file `at`) of batch `id` answered: the live holder of `tree`'s gate lock waited out, its
// `again` line written, Ok - the caller runs the gate again; with no live holder, the runner stopped with the batch open.
pub(super) fn wait(
    l: &Lane,
    id: &str,
    n: usize,
    tree: &Path,
    line: &str,
    at: &str,
) -> Result<(), String> {
    wait_within(l, id, n, tree, line, at, GIT_DIR_WAIT_S)
}

// [`wait`], git asked for the tree's git dir for up to `wait_s`.
pub(super) fn wait_within(
    l: &Lane,
    id: &str,
    n: usize,
    tree: &Path,
    line: &str,
    at: &str,
    wait_s: f64,
) -> Result<(), String> {
    let dir = match git_dir(tree, wait_s, &|| git(tree, &["rev-parse", "--absolute-git-dir"])) {
        Ok(dir) => dir,
        Err(e) => return stopped(
            l,
            id,
            format!("lane: batch {id}: make done was refused by the lane's tree's gate lock at attempt {n} and {e}, so whether a live gate holds it is not known - no change's red, nothing ejected, the runner stopped, the batch open; make lane-start resumes it ({line}): {at}"),
        ),
    };
    let holder = || l7r_gate_tree::lock::holder(&dir, Path::new("/proc"));
    held(l, id, (n, line, at), (&holder, GATE_LOCK_POLL_S))
}

// Attempt `n` (its file `at`) of batch `id`, refused by `line`: the gate lock's `holder`, asked every `poll` seconds, waited out, its
// `again` line written; with none, the runner stopped with the batch open.
fn held(
    l: &Lane,
    id: &str,
    (n, line, at): (usize, &str, &str),
    (holder, poll): (&dyn Fn() -> Option<u64>, f64),
) -> Result<(), String> {
    let Some(pid) = holder() else {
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
    gone(holder, poll);
    Ok(())
}

// A gate's live `holder` waited out: asked every `poll` seconds until there is none.
pub(super) fn gone(holder: &dyn Fn() -> Option<u64>, poll: f64) {
    while holder().is_some() {
        std::thread::sleep(std::time::Duration::from_secs_f64(poll));
    }
}

// `tree`'s git dir, `ask` (`git -C <tree> rev-parse --absolute-git-dir`'s exit, stdout and stderr) asked again until git answers,
// for up to `wait_s`. WHY (462 T637): the git dir was read from git's stdout whatever its exit, so a git that could not run or
// answer under load gave an empty path, the lock read there named no holder, and a gate the lock refused while its holder lived
// stopped the runner as "no live gate holds it now" - the lock test's red message, 10 of 10 runs with a git failing that one call
// (observed 2026-12-01; spawns failing under load are measured in this crate, 462 T638); `bring`'s wait for a killed runner's
// gate read it the same way, and would bring the tree under a live gate. Only exit 0 with a path is an answer.
//
// # Errors
//
// Git gave no answer within `wait_s`: what it last said.
pub(super) fn git_dir(
    tree: &Path,
    wait_s: f64,
    ask: &dyn Fn() -> (Option<i32>, String, String),
) -> Result<PathBuf, String> {
    let read = || match ask() {
        (Some(0), out, _) if !out.trim().is_empty() => Ok(PathBuf::from(out.trim())),
        (code, _, err) => Err(format!("exit {code:?}: {}", err.trim())),
    };
    let last = std::cell::RefCell::new(read());
    if last.borrow().is_err() {
        crate::locks::within(wait_s, || {
            let now = read();
            let done = now.is_ok();
            *last.borrow_mut() = now;
            done
        });
    }
    last.into_inner()
        .map_err(|e| format!("git -C {} could not name its git dir ({e})", tree.display()))
}

#[cfg(test)]
mod tests;
