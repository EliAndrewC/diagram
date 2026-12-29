// A gate that the tree's lock refuses is no red. A `make done` that the runner starts in the lane's tree - inside its `make land`,
// as a bisection's prefix gate, beside a tier review, or alone once its reply is in - is refused before it runs anything while
// another live `make done` holds that tree's gate lock (`rust/gate/crates/tree/src/lock.rs`). The refusal says nothing of the
// changes, so none is halved, bisected or ejected for it.
//
// The refused attempt waits while the lock's holder is alive, after one `again` line whose `why` is `gate` and which names the
// holder's pid, and then runs again on the same set. Where no live holder is left to wait for, the run stops with the batch open,
// as at a `make` that could not start. The one exception is the gate run beside a review: it is not waited for but read neither
// green nor red, and the attempt's landing gates afresh.
//
// Read as a red, the refusal would be placed on no change, and the batch would be bisected for a gate that never ran. The usual
// holder is the gate of a killed runner, which `bring.rs` waits out before it resets the tree; this file answers the refusal
// wherever it still arrives.

use std::path::{Path, PathBuf};

use serde_json::json;

use super::{git, stopped, Lane};

// The gate lock's refusal, as `rust/gate/crates/tree/src/lock.rs` words it, at the start of its line.
// PROCESS: FOREIGN_RED_EJECTS_NOTHING.unrun_gate_is_no_red
pub const GATE_REFUSED: &str = "GATE REFUSED: a `make done` is already running";

// The seconds between two readings of the lock while its holder lives. A guess: a gate runs for minutes, and one reading of the
// lock and of `/proc` costs nothing (`docs/process/audits/lane-gate-wait-poll.md`).
// PROCESS: GUESS
const GATE_LOCK_POLL_S: f64 = 1.0;

// The seconds git is asked again for a tree's git dir before the runner says that it could not answer. A guess: a git that fails
// under load answers on a later try, and a stopped runner costs more than thirty seconds of asking.
pub const GIT_DIR_WAIT_S: f64 = 30.0;

// The `why` of the `again` line a waited-out gate writes.
pub const WHY: &str = "gate";

// The refusal's line in a gate's `output`; none where the gate lock did not refuse it.
pub fn refusal(output: &str) -> Option<&str> {
    output
        .lines()
        .map(str::trim)
        .find(|x| x.starts_with(GATE_REFUSED))
}

// Answers the refused gate of attempt `n` (its file `at`) of batch `id`. Ok once the live holder of `tree`'s gate lock is waited
// out and the `again` line written, and the caller then runs the gate again. An error where there is no live holder: the run stops
// with the batch open.
pub fn wait(l: &Lane, id: &str, n: usize, tree: &Path, line: &str, at: &str) -> Result<(), String> {
    wait_within(l, id, n, tree, line, at, GIT_DIR_WAIT_S)
}

// [`wait`], with git asked for the tree's git dir for up to `wait_s`.
pub fn wait_within(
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
    let holder = || karo_gate_tree::lock::holder(&dir, Path::new("/proc"));
    held(l, id, (n, line, at), (&holder, GATE_LOCK_POLL_S))
}

// [`wait`] once the git dir is known: `holder` reads the lock's live holder and is asked every `poll` seconds. `line` is the
// refusal's.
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

// Waits a gate's live `holder` out: it is asked every `poll` seconds until there is none.
pub fn gone(holder: &dyn Fn() -> Option<u64>, poll: f64) {
    while holder().is_some() {
        std::thread::sleep(std::time::Duration::from_secs_f64(poll));
    }
}

// `tree`'s git dir. `ask` gives the exit, stdout and stderr of `git -C <tree> rev-parse --absolute-git-dir`, and is asked again
// until git answers, for up to `wait_s`. Only exit 0 with a path is an answer. A git that could not run under load prints nothing,
// and a lock looked for at that empty path names no holder: a gate refused while its holder lives would stop the runner, and
// `bring.rs` would reset the tree under a live gate.
//
// # Errors
//
// Git gave no answer within `wait_s`: what it last said.
pub fn git_dir(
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
