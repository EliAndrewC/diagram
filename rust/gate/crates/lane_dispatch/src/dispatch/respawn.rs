// PROCESS: `COORDINATOR_KEPT_AWAKE.restart_on_update`
// THE COORDINATING SESSION RESTARTED ONTO A CLAUDE CODE UPDATE (494 T91; the GM 2026-12-19: "tell when a respawn would apply an
// update and when it is safe to do without disrupting anything"), by the lane's runner, a process outside the session: run from
// inside, `claude respawn <id>` would end its own caller. Off by the tiers' knob `session-restart` until the GM has seen one go
// right. [`sweep`] runs beside the runner's step (`super::run::with_beside`), so while no runner lives no restart is made.
//
// DUE: `cliVersion` of the session's `~/.claude/jobs/<id>/state.json` differs from `claude --version`. The session is the one whose
// last Stop the handover note names (`l7r_lane::handover::seen`), so no other is ever restarted.
// SAFE ([`unsafe_now`], [`attached`], [`making`], [`gm_lately`]): its turn over, nothing in flight but background shells, no
// terminal attached (a restart closes it, 499 T25), no make run of its own, nothing the GM wrote in [`QUIET_S`]. A state file, transcript or kind of task that does not read is not safe.
// ONE TRY AN UPDATE, recorded before it is made (`l7r_lane::respawn`); a failed one says so in an `owed` line that wakes no one.
//
// WHAT `claude respawn` KEEPS, seen on a throwaway session of 2.1.353 (2026-12-19, `docs/process/COORDINATOR_KEPT_AWAKE/history.md`):
// the conversation, the flags, a scheduled job and a background shell, whose end is still reported. It ends an attached terminal's `claude attach`
// and the session's running hooks, the watchdog with them, and starts no turn; the start hook does (`pool_idle_hooks/autostart.rs`).

use std::path::Path;
use std::time::Duration;

use l7r_base::tool::ask_within;
use l7r_base::transcript::{backward, gm_wrote};
use l7r_lane::{handover, respawn, tiers};
use serde_json::{json, Value};

use crate::log;

// GUESS knob (494 T91): the seconds between two looks. An update comes days apart, and a look starts `claude --version`.
// PROCESS: GUESS
pub const CHECK_S: f64 = 60.0;
// GUESS knob (494 T91's task line): how long the GM must have written nothing.
// PROCESS: GUESS
pub const QUIET_S: f64 = 600.0;
// GUESS (494 T91): the longest a `claude` command is waited on; the throwaway's respawns took 1.2 s.
// PROCESS: GUESS
const LIMIT: Duration = Duration::from_secs(60);
// The kind of in-flight task a restart does not end: a background shell.
const SHELL: &str = "local_bash";
// The session's own variables, which the runner inherits from the session that started it: taken off the command, so `claude`
// never reads the runner as that session.
const OWN: [&str; 5] = [
    "CLAUDE_JOB_DIR",
    "CLAUDE_PID",
    "CLAUDE_CODE_SESSION_ID",
    "CLAUDE_CODE_CHILD_SESSION",
    "CLAUDECODE",
];

// What one look reads, handed in so a test gives its own.
pub struct Ask<'a> {
    pub common: &'a Path,
    pub home: &'a Path,
    // `/proc`.
    pub proc: &'a Path,
    // The `claude` program.
    pub program: &'a str,
    // Seconds since the epoch.
    pub now: f64,
}

// A look on the runner's own environment `env`, where the switch is on: the try made, where one was.
pub fn sweep(common: &Path, env: &dyn Fn(&str) -> Option<String>) -> Option<Value> {
    if !tiers::session_restarts(common) {
        return None;
    }
    let home = env("HOME")?;
    let program = super::program(env, crate::gate::exe().is_none())?;
    look(&Ask {
        common,
        home: Path::new(&home),
        proc: Path::new("/proc"),
        program: &program,
        now: l7r_base::iso::now(),
    })
}

// One look (the module's doc): the [`respawn::TRY`] line written, where a restart was made or tried.
#[must_use]
pub fn look(ask: &Ask) -> Option<Value> {
    let seen = handover::seen(ask.common)?;
    let (job, state) = job_of(ask.home, &seen.session)?;
    let from = state["cliVersion"].as_str()?;
    let at = l7r_base::layout::Layout::from_common(ask.common).switch_home();
    let version = ask_within(&at, ask.program, &["--version"], LIMIT).out;
    let to = version.split_whitespace().next()?;
    if to == from || respawn::tried(ask.common, &seen.session, to) {
        return None;
    }
    let busy = unsafe_now(&state)
        || attached(ask.proc, ask.home, &job)
        || making(ask.proc, &seen.session)
        || gm_lately(Path::new(&seen.transcript), ask.now);
    if busy {
        return None;
    }
    let tried = json!({
        "utc": l7r_gate_core::record::repo::utc_now(), "event": respawn::TRY, "session": seen.session, "job": job,
        "from": from, "to": to, "running": running(&state),
    });
    // a restart its record does not hold would be made again each look, and its session never told of it
    respawn::append(ask.common, &tried).ok()?;
    let mut args: Vec<&str> = OWN.iter().flat_map(|v| ["-u", v]).collect();
    args.extend([ask.program, "respawn", &job]);
    let said = ask_within(&at, "env", &args, LIMIT);
    let utc = l7r_gate_core::record::repo::utc_now();
    let words = format!("{} {}", said.out, said.err);
    let done = json!({"utc": utc, "event": respawn::DONE, "session": seen.session, "to": to, "ok": said.ok(), "said": words.trim()});
    let _ = respawn::append(ask.common, &done);
    if !said.ok() {
        let line = format!(
            "lane: this session's restart from Claude Code {from} to {to} failed and is not tried again: {} - `claude respawn {job}`, from outside the session, makes it by hand",
            words.trim()
        );
        let fields = json!({"line": line, "why": "respawn", l7r_lane::lane_wake::INFO: true});
        let _ = log::append(ask.common, &utc, "owed", &fields);
    }
    Some(tried)
}

// The background job of the session `session`, its id and its state: the one `<home>/.claude/jobs/<id>/state.json` naming it.
fn job_of(home: &Path, session: &str) -> Option<(String, Value)> {
    std::fs::read_dir(home.join(".claude/jobs"))
        .ok()?
        .flatten()
        .find_map(|d| {
            let text = std::fs::read_to_string(d.path().join("state.json")).ok()?;
            let state: Value = serde_json::from_str(&text).ok()?;
            (state["sessionId"] == session)
                .then(|| (d.file_name().to_string_lossy().into_owned(), state))
        })
}

// Whether `state` shows work a restart would cut: a turn not over, a question waiting on the GM (`blocked`), a message queued, or
// anything in flight but a background shell - an agent, a workflow, a monitor, a kind this does not know, or no list at all.
fn unsafe_now(state: &Value) -> bool {
    let flight = &state["inFlight"];
    let shells_alone = flight["kinds"]
        .as_array()
        .is_some_and(|k| k.iter().all(|k| k == SHELL));
    state["tempo"] != "idle"
        || state["state"] == "blocked"
        || flight["queued"] != 0
        || !shells_alone
}

// What `state` lists as running: each task's kind and label, those ended left out.
fn running(state: &Value) -> Vec<Value> {
    state["fan"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|t| t["doneAt"].is_null())
        .map(|t| json!({"kind": t["kind"], "label": t["label"]}))
        .collect()
}

// Whether the GM wrote in the `transcript` within [`QUIET_S`] of `now`, read back from its end to the session's first words older
// than that; a transcript that cannot be read says he did.
fn gm_lately(transcript: &Path, now: f64) -> bool {
    let mut lately = false;
    let read = backward::lines(transcript, &mut |raw| {
        let Ok(rec) = serde_json::from_slice::<Value>(raw) else {
            return false;
        };
        let at = rec["timestamp"].as_str().and_then(l7r_base::iso::parse);
        let old = at.is_some_and(|t| now - t >= QUIET_S);
        lately = !old && gm_wrote(&rec);
        lately || (old && rec["type"] == "assistant")
    });
    lately || read.is_err()
}

// Whether a `make` of the session `session` runs under `proc`: its environment names the session, and it is neither the session's
// wake-up (`make watchdog`, `make lane-wait`: started again after each wake) nor a child of a lane runner, which the session
// started once and which outlives it.
fn making(proc: &Path, session: &str) -> bool {
    let words = |pid: &str, file: &str| words(proc, pid, file);
    let parent = |pid: &str| -> Option<String> {
        let stat = std::fs::read_to_string(proc.join(pid).join("stat")).ok()?;
        let rest = stat.rsplit_once(") ")?.1;
        rest.split_whitespace().nth(1).map(str::to_owned)
    };
    let runner = |pid: &str| {
        let argv = words(pid, "cmdline");
        argv.iter().any(|w| w == "lane") && argv.iter().any(|w| w == "--work")
    };
    let mark = format!("CLAUDE_CODE_SESSION_ID={session}");
    let pids = std::fs::read_dir(proc).into_iter().flatten().flatten();
    pids.map(|d| d.file_name().to_string_lossy().into_owned())
        .any(|pid| {
            let argv = words(&pid, "cmdline");
            argv[0].rsplit('/').next() == Some("make")
                && !argv.iter().any(|w| w == "watchdog" || w == "lane-wait")
                && words(&pid, "environ").contains(&mark)
                && !std::iter::successors(Some(pid), |p| parent(p)).any(|p| runner(&p))
        })
}

// The NUL-separated words of the process `pid`'s `file` under `proc` (its `cmdline` or `environ`), none where it cannot be read.
fn words(proc: &Path, pid: &str, file: &str) -> Vec<String> {
    let raw = std::fs::read(proc.join(pid).join(file)).unwrap_or_default();
    raw.split(|b| *b == 0)
        .map(|w| String::from_utf8_lossy(w).into_owned())
        .collect()
}

// Whether a terminal is attached to the job `job` under `proc` (499 T25; the GM 2026-12-20 of a tab a restart closed: "I don't
// want that to happen in the future"): a live `claude attach <id|name>` client, the form a throwaway session's client showed in
// /proc on 2026-12-21 (its state file says nothing of it). A client naming another job of `home` by its id is that job's; any
// other name is counted as this one's, since `claude attach` takes part of a name too and a closed terminal is the loss, a
// restart put off a look none.
fn attached(proc: &Path, home: &Path, job: &str) -> bool {
    let jobs = home.join(".claude/jobs");
    let mut pids = std::fs::read_dir(proc).into_iter().flatten().flatten();
    pids.any(
        |d| match words(proc, &d.file_name().to_string_lossy(), "cmdline").as_slice() {
            [program, verb, target, ..] => {
                program.rsplit('/').next() == Some("claude")
                    && verb == "attach"
                    && (target == job || !jobs.join(target).join("state.json").is_file())
            }
            _ => false,
        },
    )
}

#[cfg(test)]
mod tests;
