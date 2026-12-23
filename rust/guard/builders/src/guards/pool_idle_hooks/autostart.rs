// PROCESS: `COORDINATOR_KEPT_AWAKE`
// PROCESS: `COORDINATOR_KEPT_AWAKE.coordinator_alone`
// PROCESS: `COORDINATOR_KEPT_AWAKE.watchdog_idle_wake`
//
// THE WATCHDOG STARTED AT SESSION START (477 T488): `l7r-guard --watchdog-start`, a `SessionStart` entry of
// `.claude/settings.json` run with `asyncRewake`, runs the clone's `make watchdog` (477 T398; `l7r-gate lane watchdog`) for the
// coordinator's own session and wakes it as the watchdog's exit would: the watchdog's wake lines on stderr, exit 2. Nothing else
// starts: an agent's or a sub-agent's session, a session the lane's runner started (`lane_wake::agent`), a session in any tree but
// the coordinator's (a builder's, the lane's) - each exits 0 at once. Idempotent by the watchdog's lock: one held (a watchdog of
// the clone already runs, after a resume, a clear or a compaction) starts none, and a lock the watchdog refuses is said nowhere.
// A watchdog stopped by `make watchdog-stop` or ended by an error wakes nothing, and a recorded stop starts none until `make
// watchdog` or a soft cap set since lifts it ([`stop_standing`], 477 T597; GUARD_EDIT_OK: 477 T597 the header names it). WHY:
// nothing launched the watchdog at a session's start and the pool-idle Stop named `make lane-wait` first, so the coordinator ran
// the wait alone and the watchdog stood unstarted from 477 T398's landing to 2026-12-13 ~14:30Z (owed #251).
//
// AND RESTARTED AT EACH STOP (477 T515): the watchdog exits once it has woken the session, so a second `asyncRewake` entry, on
// `Stop` beside the idle check (what starts the session's waits as its turn ends), runs the same `--watchdog-start`: where the
// watchdog woke the session and exited, the turn's end starts it again; where one runs, its lock starts none. The input is
// read alike (a `Stop`'s carries the same `session_id` and `cwd`). A start that finds the lock held stands by for it up to
// [`STANDBY_S`] and starts the watchdog again where it ended on a wake ([`stand_by`], 477 T569), so a watchdog that wakes while
// the turn end's entries run is restarted by that turn end. WHY: on 2026-12-14 the watchdog was down from 01:25Z, its
// one report made, so nothing flagged three runner builders hung from ~04:10Z on a DNS outage.
//
// A SESSION THE RUNNER RESTARTED IS TOLD SO FIRST (494 T91, [`restarted`]): the start after `claude respawn` onto an update is
// answered with the restart's words (`l7r_lane::respawn::said`) and exit 2, which starts the session's next turn - nothing else
// does, as 494 T91's throwaway session showed. The session is told by its id in the restart's record, never by its tree: it starts
// again where it was first opened, `/diagram`, which is no coordinator's tree.
// GUARD_EDIT_OK: feature 494 T91 - adding an operation: a restarted coordinator told so, its turn started
// GUARD_EDIT_OK: feature 477 T488 - adding an operation: the coordinator's watchdog started at session start, its own module
// GUARD_EDIT_OK: feature 477 T515 - adding an operation: the same start run at each Stop, so the watchdog stands again after its wake

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use serde_json::Value;

use super::{common_of, own_tree};
use l7r_base::builder_pool;
use l7r_base::state::field;
use l7r_hooks::protocol::Reply;
use l7r_lane::lane_wake;

// The test seam: the program run in place of the tree's `scripts/gates/l7r-gate.sh`.
pub(crate) const GATE_VAR: &str = "L7R_WATCHDOG_GATE";

// The coordinator's tree, where the session of `input` is the coordinator's own: no agent's or sub-agent's (`agent_id`,
// `agent_type`), not one the lane's runner started (`runner`), and standing in the tree the clone's pool registry holds for the
// coordinator, or restarted by the runner onto an update ([`restarted`]), wherever it stands; none otherwise.
pub(crate) fn coordinator_tree(input: &Value, runner: bool) -> Option<PathBuf> {
    if runner || !field(input, "agent_id").is_empty() || !field(input, "agent_type").is_empty() {
        return None;
    }
    let tree = own_tree(field(input, "cwd"))?;
    // GUARD_EDIT_OK: feature 494 T91 - adding an operation: the watchdog started again after a restart, with no act of the session's
    let common = common_of(&tree);
    if l7r_lane::respawn::restarted(&common, field(input, "session_id")) {
        return Some(l7r_base::layout::Layout::from_common(&common).coordinator());
    }
    let canon = |p: &Path| p.canonicalize().unwrap_or_else(|_| p.to_path_buf());
    builder_pool::read_all(&common)
        .iter()
        .any(|t| t.coordinator() && canon(&t.tree) == canon(&tree))
        .then_some(tree)
}

// GUARD_EDIT_OK: feature 477 T569 - fixing a guard that fires on correct work: the restart stands by for a running watchdog's wake
// PROCESS: GUESS - How long a start that finds the watchdog's lock held stands by for it to end, in seconds: UNRESEARCHED, a knob -
// the `Stop` entries' own timeout (60 s, `.claude/settings.json`), so a watchdog that wakes while the turn end's entries run is
// started again within that turn end (477 T569).
pub(crate) const STANDBY_S: f64 = 60.0;

// The knob's variable, read as seconds; [`STANDBY_S`] where unset or no number (the tests' short bound).
// GUARD_EDIT_OK: feature 477 T569 - the stand-by's knob, so a test bounds it
pub(crate) const STANDBY_VAR: &str = "L7R_WATCHDOG_STANDBY_S";

// The stand-by's bound: [`STANDBY_VAR`]'s seconds, else [`STANDBY_S`].
fn standby_s() -> f64 {
    l7r_base::env::opt(STANDBY_VAR)
        .and_then(|s| s.trim().parse().ok())
        .unwrap_or(STANDBY_S)
}

// PROCESS: NONE - How often the stand-by reads the lock again: a polling interval, UNRESEARCHED.
const STANDBY_POLL: std::time::Duration = std::time::Duration::from_millis(100);

// The watchdog's log in the lane's directory (the lane crate's `watchdog::LOG`).
const LOG: &str = "watchdog.jsonl";

// THE RESTART STANDS BY (477 T569): whether the watchdog whose lock under `common` is held ends within `wait` seconds with a wake -
// its log's last line a `wake` once the lock is free - so it is started again at once. A watchdog stopped (`make watchdog-stop`),
// ended without a line (killed) or still running at the bound is not. WHY: the Stop's restart found a running watchdog's lock
// held and started none; that watchdog then woke on a lane line and exited while the Stop's entries ran, and the lane rule read no
// lock and no starter and held the open batch with "no watchdog of this clone runs" (13:27:37Z and 13:46:32Z on 2026-12-15,
// the session's transcript and `watchdog.jsonl`), the session starting it by hand. Standing by keeps this entry's
// `--watchdog-start` in `/proc`, so the lane rule waits for the restart (`starting.rs`, 477 T560).
pub(crate) fn stand_by(common: &Path, wait: f64) -> bool {
    let until = std::time::Instant::now() + std::time::Duration::from_secs_f64(wait.max(0.0));
    while lane_wake::lock_held(common, lane_wake::WATCHDOG_LOCK) {
        if std::time::Instant::now() >= until {
            return false;
        }
        std::thread::sleep(STANDBY_POLL);
    }
    let log =
        std::fs::read_to_string(l7r_base::names::lane_dir(common).join(LOG)).unwrap_or_default();
    log.lines()
        .rev()
        .find_map(|l| serde_json::from_str::<Value>(l).ok())
        .is_some_and(|l| l["event"] == "wake")
}

// GUARD_EDIT_OK: feature 477 T597 - fixing a guard that fires on correct work: a recorded stop held across turn ends
// A STOP STANDS (477 T597): the reason of the stop `make watchdog-stop` recorded under `common`, where the log's last start or stop
// is that stop and no soft cap was set in `caps.json` under `caps` (its accounts' `set_at`) after it; none otherwise. A start
// (`make watchdog`, by hand) or a cap change lifts it. WHY: after `make watchdog-stop REASON='the weekly soft cap is reached'`
// (2026-12-16 ~02:5xZ and again ~03:5xZ) this entry started the watchdog again at the next turn end, and it woke the session on
// free trees each turn (T586, T587, r560) while no new work could start.
pub(crate) fn stop_standing(common: &Path, caps: Option<&Path>) -> Option<String> {
    let log =
        std::fs::read_to_string(l7r_base::names::lane_dir(common).join(LOG)).unwrap_or_default();
    let last = log
        .lines()
        .rev()
        .filter_map(|l| serde_json::from_str::<Value>(l).ok())
        .find(|l| l["event"] == "start" || l["event"] == "stop")?;
    let at = last["t"].as_f64().unwrap_or_default();
    // GUARD_EDIT_OK: feature 477 T597 - caps.json read for its set_at, a cap change lifting the stop
    let caps = caps.and_then(|d| std::fs::read_to_string(d.join("caps.json")).ok());
    let caps: serde_json::Map<String, Value> = caps
        .and_then(|t| serde_json::from_str(&t).ok())
        .unwrap_or_default();
    let cap_set_after = caps.values().any(|c| {
        c.get("set_at")
            .and_then(Value::as_f64)
            .is_some_and(|s| s > at)
    });
    (last["event"] == "stop" && !cap_set_after)
        .then(|| last["reason"].as_str().unwrap_or_default().to_owned())
}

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

// GUARD_EDIT_OK: feature 494 T91 - adding an operation: a restarted coordinator told so, its turn started
// PROCESS: `COORDINATOR_KEPT_AWAKE.restart_on_update`
// What the resumed session of `input` is told of the restart the lane's runner made of it, once; none for another start, a
// sub-agent, or a session with no restart untold. One that cannot be recorded as told is not said: it would be said at every start.
fn restarted(input: &Value) -> Option<String> {
    if field(input, "source") != "resume" || !field(input, "agent_id").is_empty() {
        return None;
    }
    let common = l7r_base::layout::common_dir(Path::new(field(input, "cwd")))?;
    let tried = l7r_lane::respawn::untold(&common, field(input, "session_id"))?;
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default();
    l7r_lane::respawn::told(&common, &tried, &l7r_base::iso::utc(now.as_secs())).ok()?;
    let tree = l7r_base::layout::Layout::from_common(&common).coordinator();
    Some(l7r_lane::respawn::said(&tried, &tree))
}

// `l7r-guard --watchdog-start`: the `SessionStart` input `stdin` read; for the coordinator's own session with no watchdog of its
// clone running, the watchdog run in its tree (its session id handed on, so it reads this session's transcript) and its exit
// answered ([`answer`]); exit 0 otherwise.
#[must_use]
pub fn cli(stdin: &str) -> Reply {
    let input: Value = serde_json::from_str(stdin).unwrap_or_default();
    let runner = lane_wake::agent::headless_here();
    // GUARD_EDIT_OK: feature 494 T91 - adding an operation: the restart said before any watchdog is started
    if let Some(said) = restarted(&input).filter(|_| !runner) {
        return answer(Some(0), &said);
    }
    let Some(tree) = coordinator_tree(&input, runner) else {
        return answer(None, "");
    };
    // GUARD_EDIT_OK: feature 477 T569 - fixing a guard that fires on correct work: a held lock stood by for, its wake's exit restarted
    if lane_wake::lock_held(&common_of(&tree), lane_wake::WATCHDOG_LOCK)
        && !stand_by(&common_of(&tree), standby_s())
    {
        return answer(None, "");
    }
    let caps = l7r_base::soft_cap::cap_dir(&l7r_base::env::opt);
    if let Some(why) = stop_standing(&common_of(&tree), caps.as_deref()) {
        // GUARD_EDIT_OK: feature 477 T597 - the stop named, nothing started and no one woken (exit 0)
        return Reply {
            stdout: format!("watchdog: not started - a recorded stop stands ({why}); make watchdog, or a soft cap set since, lifts it\n"),
            stderr: String::new(),
            code: 0,
        };
    }
    let gate = l7r_base::env::opt(GATE_VAR)
        .map_or_else(|| tree.join("scripts/gates/l7r-gate.sh"), PathBuf::from);
    let out = Command::new(gate)
        .args(["lane", "watchdog"])
        .current_dir(&tree)
        .env("CLAUDE_CODE_SESSION_ID", field(&input, "session_id"))
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .output();
    out.map_or_else(
        |_| answer(None, ""),
        |o| answer(o.status.code(), &String::from_utf8_lossy(&o.stdout)),
    )
}

#[cfg(test)]
mod tests;
