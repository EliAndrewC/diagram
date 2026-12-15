//! PROCESS: `COORDINATOR_KEPT_AWAKE` - The coordinating session never ends a turn with work owed and nothing set to wake it
//! PROCESS: `COORDINATOR_KEPT_AWAKE.coordinator_alone` - The coordinating session never ends a turn with work owed and nothing set to wake it
//! PROCESS: `COORDINATOR_KEPT_AWAKE.watchdog_idle_wake` - The coordinating session never ends a turn with work owed and nothing set to wake it
//!
//! THE WATCHDOG STARTED AT SESSION START (477 T488): `l7r-guard --watchdog-start`, a `SessionStart` entry of
//! `.claude/settings.json` run with `asyncRewake`, runs the clone's `make watchdog` (477 T398; `l7r-gate lane watchdog`) for the
//! coordinator's own session and wakes it as the watchdog's exit would: the watchdog's wake lines on stderr, exit 2. Nothing else
//! starts: an agent's or a sub-agent's session, a session the lane's runner started (`lane_wake::agent`), a session in any tree but
//! the coordinator's (a builder's, the lane's) - each exits 0 at once. Idempotent by the watchdog's lock: one held (a watchdog of
//! the clone already runs, after a resume, a clear or a compaction) starts none, and a lock the watchdog refuses is said nowhere.
//! A watchdog stopped by `make watchdog-stop` or ended by an error wakes nothing. WHY: nothing launched the watchdog at a session's
//! start and the pool-idle Stop named `make lane-wait` first, so the coordinator ran the wait alone and the watchdog stood unstarted
//! from 477 T398's landing to 2026-12-13 ~14:30Z (owed #251).
//!
//! AND RESTARTED AT EACH STOP (477 T515): the watchdog exits once it has woken the session, so a second `asyncRewake` entry, on
//! `Stop` beside the idle check (what starts the session's waits as its turn ends), runs the same `--watchdog-start`: where the
//! watchdog woke the session and exited, the turn's end starts it again; where one runs, its lock starts none. The input is
//! read alike (a `Stop`'s carries the same `session_id` and `cwd`). WHY: on 2026-12-14 the watchdog was down from 01:25Z, its
//! one report made, so nothing flagged three runner builders hung from ~04:10Z on a DNS outage.
// GUARD_EDIT_OK: feature 477 T488 - adding an operation: the coordinator's watchdog started at session start, its own module
// GUARD_EDIT_OK: feature 477 T515 - adding an operation: the same start run at each Stop, so the watchdog stands again after its wake

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use serde_json::Value;

use super::{common_of, own_tree};
use crate::protocol::Reply;
use crate::shared::builder_pool;
use crate::shared::lane_wake;
use crate::shared::state::field;

/// The test seam: the program run in place of the tree's `scripts/gates/l7r-gate.sh`.
pub(crate) const GATE_VAR: &str = "L7R_WATCHDOG_GATE";

/// The coordinator's tree, where the session of `input` is the coordinator's own: no agent's or sub-agent's (`agent_id`,
/// `agent_type`), not one the lane's runner started (`runner`), and standing in the tree the clone's pool registry holds for the
/// coordinator; none otherwise.
pub(crate) fn coordinator_tree(input: &Value, runner: bool) -> Option<PathBuf> {
    if runner || !field(input, "agent_id").is_empty() || !field(input, "agent_type").is_empty() {
        return None;
    }
    let tree = own_tree(field(input, "cwd"))?;
    let canon = |p: &Path| p.canonicalize().unwrap_or_else(|_| p.to_path_buf());
    builder_pool::read_all(&common_of(&tree))
        .iter()
        .any(|t| t.coordinator() && canon(&t.tree) == canon(&tree))
        .then_some(tree)
}

/// The hook's answer to the watchdog's exit `code` and `stdout`: its wake (exit 0, lines that are no stop's) on stderr, exit 2,
/// which `asyncRewake` hands the session; a stop, a refusal (its lock held, a knob) or an error silent, exit 0.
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

/// `l7r-guard --watchdog-start`: the `SessionStart` input `stdin` read; for the coordinator's own session with no watchdog of its
/// clone running, the watchdog run in its tree (its session id handed on, so it reads this session's transcript) and its exit
/// answered ([`answer`]); exit 0 otherwise.
pub(crate) fn cli(stdin: &str) -> Reply {
    let input: Value = serde_json::from_str(stdin).unwrap_or_default();
    let runner = lane_wake::agent::started();
    let Some(tree) = coordinator_tree(&input, runner) else {
        return answer(None, "");
    };
    if lane_wake::lock_held(&common_of(&tree), lane_wake::WATCHDOG_LOCK) {
        return answer(None, "");
    }
    let gate = crate::shared::env::opt(GATE_VAR)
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
