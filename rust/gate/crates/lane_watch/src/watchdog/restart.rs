// PROCESS: `COORDINATOR_KEPT_AWAKE.watchdog_guarded`
//
// `make watchdog-restart`: the running watchdog taken onto the kept tools' current build in one step. A stop and a start were two, and
// the second was forgotten: on 2026-12-24 the watchdog stood off until the GM asked.
//
// And with nobody asking ([`outrun`]): a watch that nothing woke went on for hours starting the desk's helpers and the readers by the rules
// of its old build, 57 launches in the 3.2 hours after S2556 landed. The lane's runner does the same for itself (`lane_batch`'s `built.rs`).
//
// The watch itself makes the change: at its next step it lets its lock go and runs `karo-gate.sh lane watchdog` in its own place
// (`exec`), as the lane's runner does. Its process, and so the hook entry or background command that waits on it, stays, and is still
// woken by its exit; one started from here would wake no session. The command waits until the new one's start is on the log.

use std::fs::File;
use std::path::{Path, PathBuf};
use std::process::Command;

use karo_gate_core::Reply;
use karo_gate_lane_base::program::same_program;
use karo_lane::lane_wake::WATCHDOG_LOCK;
use karo_lane_facts::runner::lock_held;
use serde_json::json;

use super::{reply, stamp, state};

// The line of the watchdog's log that asks for it.
pub const EVENT: &str = "restart";
// What the watch ends with where it was asked.
pub const TAKEN: &str = "watchdog: restarting onto the kept tools' current build";
// The program run in the tree's `karo-gate.sh`'s place, as the guard's hook entry reads it: a test's.
pub const GATE_VAR: &str = "KARO_WATCHDOG_GATE";
// How long the command waits for the new watch: the running one's step, a check it is in the middle of, and the launcher's look at
// the kept tools.
// PROCESS: GUESS
const WAIT_S: f64 = 90.0;
// PROCESS: NONE - How often it reads the log again: a polling interval, in seconds.
const POLL_S: f64 = 1.0;

// GUESS knob: how long a watch stands before it takes a new build unasked. The kept tools change some ten times an hour, and what a
// watch holds in memory alone starts afresh with each start: a grace begun, and what its wait has told of (`crate::wake::step::Waiter`).
// PROCESS: `COORDINATOR_KEPT_AWAKE.watchdog_guarded`
pub const STANDS_S: f64 = 1800.0;
// The line of the watchdog's log that says a watch took a new build unasked.
pub const TOOK: &str = "took-build";

// The kept tools' running `karo-gate` (`karo_os::kept_build`), for a process that their launcher started from them (`KARO_GATE_STARTED`, `good/karo-gate` or
// `good.<commit>/karo-gate`). None for a tree's own build or a test, which follow no kept tools.
fn kept(env: &dyn Fn(&str) -> Option<String>) -> Option<PathBuf> {
    let started = PathBuf::from(env("KARO_GATE_STARTED")?);
    let dir = started.parent()?;
    let name = dir.file_name()?.to_str()?;
    let tools = dir.parent()?;
    (name == "good" || name.starts_with("good."))
        .then(|| karo_os::kept_build::link(tools).join("karo-gate"))
}

// Whether the kept tools' program is another than `running`. One that is not there, as while a new build is laid, is no new one.
#[must_use]
pub fn outrun(env: &dyn Fn(&str) -> Option<String>, running: &Path) -> bool {
    kept(env).is_some_and(|k| k.is_file() && !same_program(running, &k))
}

// Records at `now` that the watch takes the new build.
//
// # Errors
// The line cannot be written.
pub fn took(common: &Path, now: f64) -> Result<(), String> {
    super::record(common, &json!({"utc": stamp(now), "t": now, "event": TOOK}))
}

// Whether the watch started at `since` was asked to restart.
#[must_use]
pub fn asked(common: &Path, since: f64) -> bool {
    let after = |l: &serde_json::Value| l["t"].as_f64().is_none_or(|t| t >= since);
    state::tail(common, &after)
        .iter()
        .any(|l| l["event"] == EVENT)
}

// This process replaced by `c`'s program: it returns only where that failed.
#[must_use]
pub fn live(c: &mut Command) -> std::io::Error {
    karo_os::signal::exec(c)
}

// The watch replaced by a new one, its lock `held` let go first. The reply is the failure's.
#[must_use]
pub fn again(
    common: &Path,
    env: &dyn Fn(&str) -> Option<String>,
    held: File,
    exec: &dyn Fn(&mut Command) -> std::io::Error,
) -> Reply {
    let tree = karo_text::layout::Layout::from_common(common).coordinator();
    let gate = env(GATE_VAR).map_or_else(|| karo_os::kept_build::launcher(&tree), PathBuf::from);
    karo_os::tool::flock_released(&held);
    drop(held);
    let mut c = Command::new(&gate);
    c.args(["lane", "watchdog"])
        .env("KARO_GATE_TOOLS", "1")
        .env("KARO_GATE_STALE_OK", "1");
    // what the launcher told this build of itself, which would hold the new start to it
    for v in [
        "KARO_GATE_FRESH",
        "KARO_GATE_STARTED",
        "KARO_GATE_BUILD",
        "KARO_GATE_TREE",
    ] {
        c.env_remove(v);
    }
    karo_os::kept_build::serve(&mut c, &tree);
    let e = exec(&mut c);
    reply(
        String::new(),
        format!("watchdog: {} could not be run: {e}\n", gate.display()),
        1,
    )
}

// `karo-gate lane watchdog restart` (`make watchdog-restart`): exit 0 once the new watch holds the lock, exit 1 where none runs to
// restart or none came.
#[must_use]
pub fn cli(common: &Path) -> Reply {
    cli_by(common, &crate::real::now, &crate::real::sleep)
}

// [`cli`] by the clock `now` and `sleep`.
fn cli_by(common: &Path, now: &dyn Fn() -> f64, sleep: &dyn Fn(f64)) -> Reply {
    let start = "run `make watchdog` with run_in_background: true";
    if !lock_held(common, WATCHDOG_LOCK) {
        return reply(
            String::new(),
            format!("watchdog: none runs, so there is none to restart - {start}\n"),
            1,
        );
    }
    let from = now();
    let ask = json!({"utc": stamp(from), "t": from, "event": EVENT});
    if let Err(e) = super::record(common, &ask) {
        return reply(String::new(), format!("{e}\n"), 1);
    }
    while now() - from < WAIT_S {
        sleep(POLL_S);
        let started = |l: &serde_json::Value| {
            l["event"] == "start" && l["t"].as_f64().is_some_and(|t| t > from)
        };
        if let Some(l) = state::newest(common, &started) {
            if lock_held(common, WATCHDOG_LOCK) {
                let at = l["utc"].as_str().unwrap_or_default();
                return reply(format!("watchdog: restarted onto the kept tools' current build, its lock held since {at}\n"), String::new(), 0);
            }
        }
    }
    reply(
        String::new(),
        format!(
            "watchdog: asked to restart, and no new one holds the lock after {WAIT_S} s - the running one is a build older than \
             make watchdog-restart, or it ended on a wake. Now: make watchdog-stop REASON=\"to take up new code\", then {start}\n"
        ),
        1,
    )
}

#[cfg(test)]
mod tests;
