// An agent the lane's runner started: a headless `claude -p --agent tier-cycle` in the clone for a batch's owed tier review or
// fix-up check, in place of an `owed` line that wakes the coordinating session, because each such wake costs that session several
// model calls over its whole context.
//
// Its identity is an environment marker, [`ENV`], set by the runner on the process it starts (the batch's id its value) and so on
// every hook that process runs. A top-level session carries no `agent_id`, so without the marker every hook reads one in the clone
// as the coordinator: the prompt hook would take the lane's unread lines at its first prompt, and the pool-idle Stop guard would
// hold its Stop over an owed dispatch or the heartbeat. Every hook that tells the coordinator by a payload with no `agent_id`
// therefore passes such a session: those two, the coordinator's rules (`coordinator-hooks`), the calls-per-wake count
// (`wake-calls-hooks`), the GM's filter and its promises (`escalation-hooks`, whose state the clone shares, so the agent's Stop
// would spend the coordinator's one refusal) and the idle check (`set_down_hooks::idle`, whose wake would prompt a headless session
// again). The hooks that hold every session alike (a finished run, a timed wakeup, a refused dispatch, the round caps) still hold
// it. A marker and not the session's own id: the id is the CLI's to choose, and the runner would have to write a registry every
// hook reads, where the marker travels with the process and needs no file.
//
// The `owed` line it is started for, and the line of one that ended with no reply, are the lane's (`l7r_lane::lane_wake::agent`).

use std::path::Path;

// The environment marker of a session the lane's runner started: the batch's id.
pub const ENV: &str = "L7R_LANE_AGENT";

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
// payloads and no [`ENV`]. In a hook's own environment it says nothing: every session's hooks carry it.
pub const CHILD_ENV: &str = "CLAUDE_CODE_CHILD_SESSION";

// The `/proc` the session's process is read from; a test's own where set.
pub const PROC_ENV: &str = "L7R_SESSION_PROC";

// Whether a hook's session, the hook's environment read through `env`, may be a headless builder (`crate::context::headless`): one
// the lane's runner started, or a child session, its own `claude` process carrying [`CHILD_ENV`] ([`crate::session_proc::child`]).
// The `BUILDER-BRIEF` marker in its first prompt says whether it is one; the main session is neither, so its transcript is never
// read. Child sessions count because a builder can be one without [`ENV`], and the builders' guards (the confinement and the
// context cap among them) would not hold it. The variable is asked of the session's process
// because Claude Code sets it in the coordinator's hooks too: read there, the coordinator would pass for a builder and none of its
// own rules would hold it.
#[must_use]
pub fn headless_by(env: &dyn Fn(&str) -> Option<String>) -> bool {
    started_by(env(ENV).as_deref()) || (started_by(env(CHILD_ENV).as_deref()) && child(env))
}

// Whether the session above this process was started by another, read from [`PROC_ENV`]'s `/proc`.
fn child(env: &dyn Fn(&str) -> Option<String>) -> bool {
    let proc = env(PROC_ENV).unwrap_or_else(|| "/proc".to_owned());
    crate::session_proc::child(Path::new(&proc), std::process::id(), CHILD_ENV)
}

// The same, of this process's (a hook's) own environment - and so the test every guard that tells the coordinating session by a
// payload with no `agent_id` reads: neither a runner's nor a child session, it is the main session. [`started`] alone would give a
// child-session builder the coordinator's wake notice and owed line. The runner's restart of the coordinator takes [`CHILD_ENV`]
// off its command (`lane_dispatch/src/dispatch/respawn.rs`'s `OWN`), so the coordinator's process never carries it.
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

// A session over the test process, for every guard's test that tells the coordinator from a builder.
#[cfg(any(test, feature = "test-env"))]
pub mod testkit;

#[cfg(test)]
mod tests;
