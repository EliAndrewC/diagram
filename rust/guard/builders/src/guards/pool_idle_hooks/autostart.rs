// PROCESS: `COORDINATOR_KEPT_AWAKE`
// PROCESS: `COORDINATOR_KEPT_AWAKE.coordinator_alone`
// PROCESS: `COORDINATOR_KEPT_AWAKE.watchdog_idle_wake`
//
// THE WATCHDOG STARTED AT SESSION START: `karo-guard --watchdog-start`, a `SessionStart` entry of `.claude/settings.json` run with
// `asyncRewake`, runs the clone's `make watchdog` (`karo-gate lane watchdog`) for the coordinator's own session and wakes it as the
// watchdog's exit would: the watchdog's wake lines on stderr, exit 2. Without it the session would have to start its own wake source
// by hand, and one that forgot would sleep through what the watchdog finds.
//
// Nothing else starts: an agent's or a sub-agent's session, a session the lane's runner started or a child session
// (`lane_wake::agent`), a session in any tree but the coordinator's (a builder's, the lane's) - each exits 0 at once. Where a
// watchdog of the clone already runs (after a resume, a clear or a compaction), none is started. A watchdog stopped by `make
// watchdog-stop` or ended by an error wakes nothing, and a recorded stop starts none until `make watchdog` or a soft cap set since
// lifts it ([`watchdog::stop_standing`]).
//
// AND RESTARTED AT EACH STOP: the watchdog exits once it has woken the session, so a second `asyncRewake` entry, on `Stop` beside
// `karo-hook Stop`, runs the same `--watchdog-start`: where the watchdog woke the session and exited, the turn's end starts it again.
// The input is read alike (a `Stop`'s carries the same `session_id` and `cwd`). A start that finds one running stands by for it up
// to [`STANDBY_S`] and starts the watchdog again where it ended on a wake ([`stand_by`]), so a watchdog that wakes while the turn
// end's entries run is restarted by that turn end.
//
// A SESSION THE RUNNER RESTARTED IS TOLD SO FIRST ([`restarted`]): the start after `claude respawn` onto an update is answered with
// the restart's words (`karo_lane::respawn::said`) and exit 2, which starts the session's next turn - nothing else does. The session
// is told by its id in the restart's record, never by its tree: it starts again where it was first opened, which need not be the
// coordinator's tree.

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use serde_json::Value;

use super::starting::{Clock, REAL};
use super::{common_of, own_tree};
use karo_base::state::field;
use karo_hooks::protocol::Reply;
use karo_lane::lane_wake::{self, watchdog};
use karo_lane_facts::agent;
use karo_lane_facts::runner;
use karo_text::builder_pool;

// The test seam: the program run in place of the tree's `scripts/gates/karo-gate.sh`.
pub(crate) const GATE_VAR: &str = "KARO_WATCHDOG_GATE";

// The coordinator's tree, where the session of `input` is the coordinator's own: no agent's or sub-agent's (`agent_id`,
// `agent_type`), not one the lane's runner started nor a child session (`runner`), and standing in the tree the clone's pool registry
// holds for the coordinator, or restarted by the runner onto an update and told so (`karo_lane::respawn::restarted`), wherever it
// stands; none otherwise.
pub(crate) fn coordinator_tree(input: &Value, runner: bool) -> Option<PathBuf> {
    if runner || !field(input, "agent_id").is_empty() || !field(input, "agent_type").is_empty() {
        return None;
    }
    let tree = own_tree(field(input, "cwd"))?;
    let common = common_of(&tree);
    if karo_lane::respawn::restarted(&common, field(input, "session_id")) {
        return Some(karo_text::layout::Layout::from_common(&common).coordinator());
    }
    let canon = |p: &Path| p.canonicalize().unwrap_or_else(|_| p.to_path_buf());
    builder_pool::read_all(&common)
        .iter()
        .any(|t| t.coordinator() && canon(&t.tree) == canon(&tree))
        .then_some(tree)
}

// PROCESS: GUESS - How long a start that finds a watchdog running stands by for it to end, in seconds: a knob, set to
// the 60 s timeout of the `karo-hook Stop` entry in `.claude/settings.json`, so a watchdog that wakes while the turn end's entries run
// is started again within that turn end.
pub(crate) const STANDBY_S: f64 = 60.0;

// The knob's variable, read as seconds; [`STANDBY_S`] where unset or no number (the tests' short bound).
pub(crate) const STANDBY_VAR: &str = "KARO_WATCHDOG_STANDBY_S";

// The stand-by's bound: [`STANDBY_VAR`]'s seconds, else [`STANDBY_S`].
fn standby_s() -> f64 {
    karo_text::env::opt(STANDBY_VAR)
        .and_then(|s| s.trim().parse().ok())
        .unwrap_or(STANDBY_S)
}

// PROCESS: NONE - How often the stand-by reads the lock again: a polling interval.
const STANDBY_POLL: std::time::Duration = std::time::Duration::from_millis(100);

// THE RESTART STANDS BY: whether the watchdog whose lock under `common` is held ends within `wait` seconds with a wake - its log's
// last line a `wake` once the lock is free - so it is started again at once. A watchdog stopped (`make watchdog-stop`), ended without
// a line (killed) or still running at the bound is not. Without the wait, a watchdog that woke the session while the Stop's entries
// ran would be found running by its restart and gone by the time the lane rule looked, and the Stop would be held for want of one.
// Standing by also keeps this entry's `--watchdog-start` in `/proc`, which the lane rule counts as a watchdog being started
// (`starting.rs`).
pub(super) fn stand_by(common: &Path, wait: f64, clock: Clock) -> bool {
    let until = (clock.now)() + std::time::Duration::from_secs_f64(wait.max(0.0));
    while runner::lock_held(common, lane_wake::WATCHDOG_LOCK) {
        if (clock.now)() >= until {
            return false;
        }
        (clock.pause)(STANDBY_POLL);
    }
    // what went to the desk's helper woke nobody
    watchdog::newest(common, &|l| l[watchdog::DESK] != true).is_some_and(|l| l["event"] == "wake")
}

// A WATCHDOG KILLED IS STARTED AGAIN: whether the run of the gate that ended with `code` was ended by a signal - there is no exit code,
// or it is its launcher's, 128 plus the signal's number - where a wake, a stop and a refusal end it by themselves. A killed watchdog
// says nothing, so without this nothing would start another till the session's next turn end.
pub(crate) fn killed(code: Option<i32>) -> bool {
    code.is_none_or(|c| c > 128)
}

// PROCESS: GUESS - How many times one entry starts a killed watchdog again: three, so one that something kills each time is left to
// the stall watchdog, which says it is down.
const RESTARTS: usize = 3;
// PROCESS: GUESS - The pause before each, so what killed one is not still at work: one second.
const RESTART_WAIT: std::time::Duration = std::time::Duration::from_secs(1);

// The hook's answer to the watchdog's exit `code` and `stdout`: its wake (exit 0, lines that are no stop's) on stderr, exit 2,
// which `asyncRewake` hands the session; a stop, a refusal (its lock held, a knob) or an error silent, exit 0.
pub(crate) fn answer(code: Option<i32>, stdout: &str) -> Reply {
    let woke =
        code == Some(0) && !stdout.trim().is_empty() && !stdout.starts_with("watchdog: stopped");
    Reply {
        stdout: String::new(),
        stderr: if woke {
            stdout.to_owned()
        } else {
            String::new()
        },
        code: if woke { 2 } else { 0 },
    }
}

// PROCESS: `COORDINATOR_KEPT_AWAKE.restart_on_update`
// What the resumed session of `input` is told of the restart the lane's runner made of it, once; none for another start, a
// sub-agent, or a session with no restart untold. One that cannot be recorded as told is not said: it would be said at every start.
fn restarted(input: &Value) -> Option<String> {
    if field(input, "source") != "resume" || !field(input, "agent_id").is_empty() {
        return None;
    }
    let common = karo_text::layout::common_dir(Path::new(field(input, "cwd")))?;
    let tried = karo_lane::respawn::untold(&common, field(input, "session_id"))?;
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default();
    karo_lane::respawn::told(&common, &tried, &karo_os::iso::utc(now.as_secs())).ok()?;
    let tree = karo_text::layout::Layout::from_common(&common).coordinator();
    Some(karo_lane::respawn::said(&tried, &tree))
}

// `karo-guard --watchdog-start`: the input `stdin` of a `SessionStart` or a `Stop` read; a restarted session told so; for the
// coordinator's own session with no watchdog of its clone running, the watchdog run in its tree (its session id handed on, so it
// reads this session's transcript) and its exit answered ([`answer`]); exit 0 otherwise.
#[must_use]
pub fn cli(stdin: &str) -> Reply {
    cli_by(stdin, REAL, &|gate| gate.output())
}

// [`cli`] by the `clock` it waits on and what runs the gate.
pub(super) fn cli_by(
    stdin: &str,
    clock: Clock,
    run: &dyn Fn(&mut Command) -> std::io::Result<std::process::Output>,
) -> Reply {
    let input: Value = serde_json::from_str(stdin).unwrap_or_default();
    let runner = agent::headless_here();
    // the restart is said before any watchdog is started: this exit starts the turn whose end starts one
    if let Some(said) = restarted(&input).filter(|_| !runner) {
        return answer(Some(0), &said);
    }
    let Some(tree) = coordinator_tree(&input, runner) else {
        return answer(None, "");
    };
    // the stall watchdog's stand-in wakes no one, so it counts as none running: the watchdog started below takes its lock over
    if watchdog::attended(&common_of(&tree)) && !stand_by(&common_of(&tree), standby_s(), clock) {
        return answer(None, "");
    }
    let caps = karo_base::soft_cap::cap_dir(&karo_text::env::opt);
    if let Some((why, _)) = watchdog::stop_standing(&common_of(&tree), caps.as_deref()) {
        // the stop is named, nothing started and no one woken (exit 0)
        return Reply {
            stdout: format!("watchdog: not started - a recorded stop stands ({why}); make watchdog, or a soft cap set since, lifts it\n"),
            stderr: String::new(),
            code: 0,
        };
    }
    let gate = karo_text::env::opt(GATE_VAR)
        .map_or_else(|| karo_os::kept_build::launcher(&tree), PathBuf::from);
    let run = || {
        let mut asked = Command::new(&gate);
        asked
            .args(["lane", "watchdog"])
            .current_dir(&tree)
            // develop's shared tools, no build: from 3:52 PM ET on 2026-12-23 each turn's start stood in line for a compile of the
            // tree's own tools, and the GM's status line read "watchdog down"
            .env("KARO_GATE_TOOLS", "1")
            .env("KARO_GATE_STALE_OK", "1")
            .env("CLAUDE_CODE_SESSION_ID", field(&input, "session_id"))
            .stdin(Stdio::null())
            .stderr(Stdio::null());
        run(karo_os::kept_build::serve(&mut asked, &tree))
    };
    let mut out = run();
    for _ in 0..RESTARTS {
        if !out.as_ref().is_ok_and(|o| killed(o.status.code())) {
            break;
        }
        (clock.pause)(RESTART_WAIT);
        out = run();
    }
    out.map_or_else(
        |_| answer(None, ""),
        |o| answer(o.status.code(), &String::from_utf8_lossy(&o.stdout)),
    )
}

#[cfg(test)]
pub(super) mod tests;
