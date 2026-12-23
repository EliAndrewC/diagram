// AN AGENT THE LANE'S RUNNER STARTED (feature 468 T78; T77's gap): a headless `claude -p --agent tier-cycle` the runner starts in
// the clone for a batch's owed tier review or fix-up check, in place of an `owed` line that wakes the coordinating session. WHY: on
// 2026-12-02 each such wake cost the coordinator 8 to 10 model calls, each re-reading 400k to 600k tokens of context (the reviewer
// notes' fiftieth entry, `specs/449-rust-codebase/port-talk-gm-goal.md`).
//
// ITS IDENTITY IS AN ENVIRONMENT MARKER, [`ENV`], set by the runner on the process it starts (the batch's id its value) and so on
// every hook that process runs: a top-level session carries no `agent_id`, and before this every hook read one in the clone as the
// coordinator - the prompt hook (`clone-sync-hooks`) took the lane's unread lines at its first prompt and synced the clone, and
// the pool-idle Stop guard held its Stop over a free tree, an owed dispatch or the heartbeat. Both pass such a session by
// [`started`]; and since 468 T81, by a reading of every hook that tells the coordinator by a payload with no `agent_id`, so do
// the thin coordinator's rules (`coordinator-hooks`), the calls-per-wake count (`wake-calls-hooks`), the GM's filter and its
// promises (`escalation-hooks`, whose state the clone shares: the agent's Stop spent the coordinator's one refusal) and the idle
// check (`set_down_hooks::idle`, whose wake would re-prompt a headless session). The hooks that hold every session alike (a
// finished run, a timed wakeup, a refused dispatch, the round caps) still hold it. The marker was chosen over the session's own id (a decision, the easier route): the id is the CLI's to choose, and
// the runner would have to write a registry every hook reads; the marker travels with the process and needs no file.
//
// ITS `owed` LINE IS MOVED (`MOVED` true, its [`PID`] and [`LOG`] beside it): [`super::take_unread`] passes it over, so neither the
// prompt nor `make lane-wait` wakes the coordinator, and [`super::owed::dispatch_owed`] reads it dispatched, so the Stop is not
// held for it. The coordinator is woken ONLY WHERE THE AGENT ENDS WITHOUT ITS REPLY RECORDED: the runner's sweep (the lane crate's
// `moves.rs`) finds such a line by [`stranded`] and writes the same line again unmoved, which wakes as every `owed` line does.
// GUARD_EDIT_OK: feature 468 T78 - adding an operation: a runner-started lane agent's identity and its moved owed line

use std::path::Path;

use serde_json::Value;

use super::owed;
use crate::lane_log::{batches, lines_of, BatchState, REVIEW_FIELD};
use l7r_base::names::lane_dir;
use l7r_base::names::LANE_LOG;

// The environment marker of a session the lane's runner started: the batch's id.
pub const ENV: &str = "L7R_LANE_AGENT";
// The `owed` line's field, true where the runner dispatched the agent itself.
pub const MOVED: &str = "moved";
// The `owed` line's field naming the process the runner started.
pub const PID: &str = "pid";
// The `owed` line's field naming the file the agent's output goes to.
pub const LOG: &str = "agent_log";

// Whether the marker's value `var` names a runner-started session: set and not empty.
#[must_use]
pub fn started_by(var: Option<&str>) -> bool {
    var.is_some_and(|v| !v.trim().is_empty())
}

// Whether this process (a hook) runs in a session the lane's runner started.
// PROCESS: `COORDINATOR_ONLY_ORCHESTRATES.main_session_alone`
#[must_use]
pub fn started() -> bool {
    started_by(l7r_base::env::opt(ENV).as_deref())
}

// The variable Claude Code sets in the environment a session's hooks and shells run in, and so in the process of a session one of
// those shells starts: the `claude -p --agent builder` a builder dispatch starts in its tree, with no `agent_id` in its hooks'
// payloads and no [`ENV`] (500 T25). In a hook's own environment it says nothing: every session's hooks carry it (502 T36).
pub const CHILD_ENV: &str = "CLAUDE_CODE_CHILD_SESSION";

// The `/proc` the session's process is read from; a test's own where set.
pub const PROC_ENV: &str = "L7R_SESSION_PROC";

// Whether a hook's session, the hook's environment read through `env`, may be a HEADLESS BUILDER (`crate::context::headless`): one
// the lane's runner started, or a child session, its own `claude` process carrying [`CHILD_ENV`] ([`super::session_proc::child`]).
// The `BUILDER-BRIEF` marker in its first prompt says whether it is one; the main session is neither, so its transcript is never
// read. WHY (500 T25, observed 2026-12-21, method: each `claude` process's environment read from /proc): the six builders running
// then were child sessions without [`ENV`], so `last-run-hooks` never put its stand-in `make` on their PATH - 500 T20's `timeout 170
// make builder-checks` asks were cut whole, the check started over each time - and the confinement, the context cap and the claims
// split did not hold them either. WHY THE PROCESS (502 T36): 500 T25 and T29 read the variable from the hook's environment, which
// Claude Code sets for the coordinator's hooks too, so from 2026-12-21T13:35Z to 12-22T18:25Z the coordinator read as a builder: no
// watchdog started, no owed line, wake notice, thin-coordinator rule or escalation rule held it.
// GUARD_EDIT_OK: 502 T36 - fixing guards that read the coordinator as a builder: the variable asked of the session's own process
#[must_use]
pub fn headless_by(env: &dyn Fn(&str) -> Option<String>) -> bool {
    started_by(env(ENV).as_deref()) || (started_by(env(CHILD_ENV).as_deref()) && child(env))
}

// Whether the session above this process was started by another, read from [`PROC_ENV`]'s `/proc`.
fn child(env: &dyn Fn(&str) -> Option<String>) -> bool {
    let proc = env(PROC_ENV).unwrap_or_else(|| "/proc".to_owned());
    super::session_proc::child(Path::new(&proc), std::process::id(), CHILD_ENV)
}

// The same, of this process's (a hook's) own environment - and so the test every guard that tells the coordinating session by a
// payload with no `agent_id` reads (500 T29): neither a runner's nor a child session, it is the main session.
// WHY (500 T29, observed 2026-12-21 in 500 T25's and T29's own transcripts): those guards read only [`started`], so a child-session
// builder was given the coordinator's WAKE NOTICE and owed line at its prompts. The runner's restart of the coordinator takes
// [`CHILD_ENV`] off its command (`lane_dispatch/src/dispatch/respawn.rs`'s `OWN`), so the coordinator's process never carries it.
// PROCESS: `COORDINATOR_ONLY_ORCHESTRATES.main_session_alone`
#[must_use]
pub fn headless_here() -> bool {
    headless_by(&l7r_base::env::opt)
}

// Whether the agent process `pid` the runner started for `batch` still lives, read from `proc` (`/proc`): its directory there, a
// state that is no zombie's, and its environment holding the marker for that batch - so a process id the system gave again to
// another process reads as ended.
#[must_use]
pub fn lives(proc: &Path, pid: u64, batch: &str) -> bool {
    let at = proc.join(pid.to_string());
    let stat = std::fs::read_to_string(at.join("stat")).unwrap_or_default();
    let state = stat
        .rfind(')')
        .and_then(|i| stat[i + 1..].split_whitespace().next())
        .unwrap_or("Z");
    let marker = format!("{ENV}={batch}");
    let env = std::fs::read(at.join("environ")).unwrap_or_default();
    !matches!(state, "Z" | "X") && env.split(|b| *b == 0).any(|kv| kv == marker.as_bytes())
}

// The `owed` line of each open batch of the lane under `common` whose review or fix-up check the runner dispatched (its last
// `owed` line carrying the bundle is [`MOVED`]), whose agent no longer lives ([`lives`], `proc`) and whose reply is not recorded:
// the lines the runner writes again unmoved, so the coordinator is woken for them.
#[must_use]
pub fn stranded(common: &Path, proc: &Path) -> Vec<Value> {
    let lane = lines_of(&lane_dir(common).join(LANE_LOG));
    batches(&lane)
        .into_iter()
        .filter(|b| b.open() && b.state == BatchState::Reviewing)
        .filter_map(|b| {
            b.lines
                .iter()
                .rev()
                .find(|x| x["event"] == "owed" && x[REVIEW_FIELD].is_string())
                .filter(|x| x[MOVED] == true)
                .filter(|x| !lives(proc, x[PID].as_u64().unwrap_or(0), &b.id))
                .filter(|x| !owed::replied(common, &b.id, x["fixup"].as_str()))
                .cloned()
        })
        .collect()
}

// A session over the test process, for every guard's test that tells the coordinator from a builder (502 T36).
#[cfg(any(test, feature = "test-env"))]
pub mod testkit;

#[cfg(test)]
mod tests;
