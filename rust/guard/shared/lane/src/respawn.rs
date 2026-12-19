// PROCESS: `COORDINATOR_KEPT_AWAKE.restart_on_update`
// THE COORDINATING SESSION'S RESTARTS ONTO AN UPDATE (494 T91; the GM 2026-12-19: "tell when a respawn would apply an update and
// when it is safe to do without disrupting anything"): the record both sides read, `l7r-lane/respawn.jsonl`. The lane's runner
// (`lane_dispatch/src/dispatch/respawn.rs`) writes a [`TRY`] line before it runs `claude respawn` and a [`DONE`] line after; the
// restarted session's start hook (`pool_idle_hooks/autostart.rs`) says the last restart not yet said ([`untold`]) and writes a
// [`TOLD`] line. The switch is the tiers' knob `session-restart` ([`crate::tiers::SESSION_RESTART`]), `off` by default.
// GUARD_EDIT_OK: feature 494 T91 - adding an operation, the restart's record shared by the runner and the start hook

use std::io::Write as _;
use std::path::{Path, PathBuf};

use serde_json::{json, Value};

use l7r_base::names::lane_dir;

// The record's file, in the lane's directory.
pub const LOG: &str = "respawn.jsonl";
// The event of a restart about to be made: its session, job, versions (`from`, `to`) and what ran (`running`).
pub const TRY: &str = "try";
// The event of a restart's outcome (`ok`, `said`).
pub const DONE: &str = "done";
// The event of a restart the session was told of.
pub const TOLD: &str = "told";

fn path(common: &Path) -> PathBuf {
    lane_dir(common).join(LOG)
}

// The record's lines, a torn one skipped.
#[must_use]
pub fn lines(common: &Path) -> Vec<Value> {
    let text = std::fs::read_to_string(path(common)).unwrap_or_default();
    text.lines()
        .filter_map(|l| serde_json::from_str(l).ok())
        .collect()
}

// One line appended.
//
// # Errors
// The record cannot be written.
pub fn append(common: &Path, line: &Value) -> std::io::Result<()> {
    std::fs::create_dir_all(lane_dir(common))?;
    let mut f = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(path(common))?;
    writeln!(f, "{line}")
}

// ONE TRY AN UPDATE: whether a restart of `session` onto the version `to` was tried, whatever came of it.
#[must_use]
pub fn tried(common: &Path, session: &str, to: &str) -> bool {
    lines(common)
        .iter()
        .any(|l| l["event"] == TRY && l["session"] == session && l["to"] == to)
}

// The last restart tried of `session` that it was not told of; none where that try failed, for then it never restarted.
#[must_use]
pub fn untold(common: &Path, session: &str) -> Option<Value> {
    let own: Vec<Value> = lines(common)
        .into_iter()
        .filter(|l| l["session"] == session)
        .collect();
    let at = own.iter().rposition(|l| l["event"] == TRY)?;
    let over = own[at..]
        .iter()
        .any(|l| l["event"] == TOLD || (l["event"] == DONE && l["ok"] == false));
    (!over).then(|| own[at].clone())
}

// The restart `tried` written as told to its session at `utc`.
//
// # Errors
// The record cannot be written.
pub fn told(common: &Path, tried: &Value, utc: &str) -> std::io::Result<()> {
    append(
        common,
        &json!({"utc": utc, "event": TOLD, "session": tried["session"], "to": tried["to"]}),
    )
}

// Whether `session` was restarted and told so: it stands where it was first opened and not in its tree, so it is known by its id.
#[must_use]
pub fn restarted(common: &Path, session: &str) -> bool {
    lines(common)
        .iter()
        .any(|l| l["event"] == TOLD && l["session"] == session)
}

// What the restarted session is told of the restart `tried`, `tree` the coordinator's tree. It
// informs and asks for one line to the GM; it gives no other order, a hook's words being no one's request (494 T91's throwaway
// declined one). Each kind as that throwaway showed it: a shell goes on and reports its end; the rest is said as stopped.
#[must_use]
pub fn said(tried: &Value, tree: &Path) -> String {
    let word = |k: &str| tried[k].as_str().unwrap_or("an unread version").to_owned();
    let ran = |shell: bool| -> String {
        let of_kind = tried["running"]
            .as_array()
            .into_iter()
            .flatten()
            .filter(|r| (r["kind"] == "shell") == shell);
        of_kind
            .map(|r| {
                let (kind, label) = (r["kind"].as_str(), r["label"].as_str());
                format!(
                    "\n  - {}: {}",
                    kind.unwrap_or("task"),
                    label.unwrap_or("no label")
                )
            })
            .collect()
    };
    let mut out = format!(
        "RESTARTED: the lane's runner restarted this session from Claude Code {} to {} (make tiers, session-restart).\n\
         Tell the GM so in one line; a terminal attached before it closed, and `claude attach {}` opens it again.\n\
         - The watchdog stopped; the end of this turn starts it again in {}.",
        word("from"),
        word("to"),
        tried["job"].as_str().unwrap_or("<id>"),
        tree.display()
    );
    let (shells, rest) = (ran(true), ran(false));
    if !shells.is_empty() {
        out += "\n- Background commands, which go on and report their end here (the disk alarm, where it is listed):";
        out += &shells;
    }
    if !rest.is_empty() {
        out += "\n- Stopped; each starts again by the call that first started it:";
        out += &rest;
    }
    out + "\n"
}

#[cfg(test)]
mod tests;
