//! PROCESS: `POOL_TREES_KEPT_BUSY`
//!
//! THE COORDINATOR WATCHDOG (477 T398, RN-188; the GM's ask of 2026-12-12 in 477's request: a mechanical background check of
//! the Stop hooks' conditions that wakes the session when nothing is happening): `make watchdog`, run by the coordinator with
//! `run_in_background: true`, checks every [`EVERY_S`] the conditions its Stop hooks hold a stop over ([`find`]) and exits with
//! the ones that hold - its exit's notice wakes the session - but only where the session has also been inactive [`IDLE_S`] (its
//! transcript's last write), so it never wakes the session for something it has already begun; a check with nothing found, or a
//! session at work, wakes nothing. Each start, wake and stop is one line of `l7r-lane/watchdog.jsonl` (its time, the conditions and
//! the idle seconds), and `make watchdog-report` ([`judge`]) prints the share of wakes the session acted on within [`ACT_S`], so the
//! knobs are tuned from figures. A session rightly idle says why with `make watchdog-stop REASON=`, recorded; the running watchdog
//! ends at its next check. A held tree whose run-list builder ended with its report written and nothing left in it is freed by
//! the watch itself, a `release` line, and the watch goes on; one whose end owed the session is left to that end's own line
//! ([`heal`], 477 T547). One a clone: its lock ([`l7r_shared::lane_wake::WATCHDOG_LOCK`]) refuses a second, and the pool-idle
//! Stop's unwoken rule (477 T385) reads the lock as a wake source. WHY: on 2026-12-11 the coordinator sat idle about 16 hours with
//! work owed and nothing to wake it, and on 2026-12-12 it owed an act whose condition already held (477 request.md).

use std::fmt::Write as _;
use std::io::Write as _;
use std::path::Path;

use l7r_gate_core::Reply;
use serde_json::{json, Value};

use crate::runner;

pub mod find;
pub mod heal;
pub mod judge;
pub mod orphan;

pub use find::Finding;

/// GUESS knob (`LANE_WATCHDOG_S`, 477 T398): the seconds between two checks. About a minute, as the GM asked on 2026-12-12
/// (477's request); each check reads the owed list, the pool, the lane's log and a walk of the ranking - well under a second, a
/// GUESS (unmeasured).
/// PROCESS: GUESS
pub const EVERY_S: f64 = 60.0;
/// The knob's variable.
pub const EVERY_KNOB: &str = "LANE_WATCHDOG_S";
/// GUESS knob (`LANE_WATCHDOG_IDLE_S`, 477 T398): how long the session must have written nothing to its transcript before a
/// finding wakes it. A minute, within the range of 30 s to two minutes the GM gave on 2026-12-12 (477's request): a turn at work
/// writes a line at each tool call, so a minute's silence is a session stopped, or one waiting on a long call.
/// PROCESS: GUESS
pub const IDLE_S: f64 = 60.0;
/// The knob's variable.
pub const IDLE_KNOB: &str = "LANE_WATCHDOG_IDLE_S";
/// GUESS knob (`LANE_WATCHDOG_ACT_S`, 477 T398): the window after a wake in which an act of the session's makes the wake correct
/// (`judge`). Ten minutes: a brief, a dispatch or a closed owed item follows a wake within a few turns.
/// PROCESS: GUESS
pub const ACT_S: f64 = 600.0;
/// The knob's variable.
pub const ACT_KNOB: &str = "LANE_WATCHDOG_ACT_S";
/// The watchdog's log, in the lane's directory.
pub const LOG: &str = "watchdog.jsonl";

/// One watch, its seams handed in so a test drives it.
pub struct Watch<'a> {
    pub common: &'a Path,
    pub every_s: f64,
    pub idle_s: f64,
    pub now: &'a dyn Fn() -> f64,
    pub sleep: &'a dyn Fn(f64),
    /// The conditions that hold now.
    pub find: &'a dyn Fn() -> Vec<Finding>,
    /// The session's last activity, epoch seconds; none where it cannot be read (then any finding wakes).
    pub active: &'a dyn Fn() -> Option<f64>,
    /// The lane's owed lines taken at a wake on them, the mark moved (477 T494, `crate::wake::take_owing`).
    pub take: &'a dyn Fn() -> Vec<String>,
    /// The trees freed this check, one line each ([`heal`], 477 T547): each check's, whether the session is idle or not.
    pub heal: &'a dyn Fn() -> Vec<Value>,
}

/// The clone's event logs' directory: where the coordinator's tree writes them (`event_log_hooks::log_path`).
fn events_dir(common: &Path) -> std::path::PathBuf {
    let log = l7r_shared::guards::event_log_hooks::log_path(&crate::wake::pool_tree(common), "");
    log.parent().unwrap_or(common).to_path_buf()
}

/// The log's path under `common`.
fn log_path(common: &Path) -> std::path::PathBuf {
    l7r_shared::lane_wake::dir(common).join(LOG)
}

/// One line appended to the log.
fn record(common: &Path, line: &Value) -> Result<(), String> {
    let path = log_path(common);
    let mut f = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&path)
        .map_err(|e| format!("watchdog: {}: {e}", path.display()))?;
    writeln!(f, "{line}").map_err(|e| format!("watchdog: {}: {e}", path.display()))
}

/// The log's lines, a torn one skipped.
#[must_use]
pub fn lines(common: &Path) -> Vec<Value> {
    let text = std::fs::read_to_string(log_path(common)).unwrap_or_default();
    text.lines()
        .filter_map(|l| serde_json::from_str(l).ok())
        .collect()
}

/// `t`'s stamp, `YYYY-MM-DDTHH:MM:SSZ`.
#[must_use]
pub fn stamp(t: f64) -> String {
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "epoch seconds"
    )]
    l7r_shared::owed_due::stamp(t as u64)
}

/// The reason of a stop recorded at or after `since`, where one is.
fn stopped_since(common: &Path, since: f64) -> Option<String> {
    lines(common)
        .into_iter()
        .filter(|l| l["event"] == "stop" && l["t"].as_f64().is_some_and(|t| t >= since))
        .find_map(|l| l["reason"].as_str().map(str::to_owned))
}

/// The watch: a start line, then a check every `every_s` until a stop recorded since the start ends it (its line), or a finding
/// holds with the session inactive `idle_s` - its wake line recorded, the findings' lines and the restart said. Each check first
/// frees the trees that mend themselves (`heal`, a `release` line each), waking no one.
///
/// # Errors
/// A line of the log cannot be written.
pub fn watch(w: &Watch) -> Result<Vec<String>, String> {
    let started = (w.now)();
    record(
        w.common,
        &json!({"utc": stamp(started), "t": started, "event": "start"}),
    )?;
    loop {
        (w.sleep)(w.every_s);
        let now = (w.now)();
        if let Some(why) = stopped_since(w.common, started) {
            return Ok(vec![format!("watchdog: stopped ({why})")]);
        }
        // 477 T547: what mends itself is mended, recorded, and the watch goes on
        for freed in (w.heal)() {
            let mut line = json!({"utc": stamp(now), "t": now, "event": heal::EVENT});
            for (k, v) in freed.as_object().into_iter().flatten() {
                line[k] = v.clone();
            }
            record(w.common, &line)?;
        }
        let found = (w.find)();
        let idle = (w.active)().map(|t| (now - t).max(0.0));
        if found.is_empty() || idle.is_some_and(|i| i < w.idle_s) {
            continue;
        }
        // 477 T494: the lane's lines taken as the wait takes them; where another reader (the prompt's) took them first, none
        let mut found = found;
        if let Some(i) = found.iter().position(|f| f.kind == find::LANE) {
            let taken = (w.take)();
            if taken.is_empty() {
                found.remove(i);
            } else {
                found[i].line = taken.join("\n");
            }
            if found.is_empty() {
                continue;
            }
        }
        let said: Vec<Value> = found
            .iter()
            .map(|f| json!({"kind": f.kind, "line": f.line, "evidence": f.evidence}))
            .collect();
        record(
            w.common,
            &json!({"utc": stamp(now), "t": now, "event": "wake", "idle_s": idle, "found": said}),
        )?;
        let mut out: Vec<String> = found.into_iter().map(|f| f.line).collect();
        out.push(RESTART.to_owned());
        return Ok(out);
    }
}

/// The wake's last line: what the session does next.
pub const RESTART: &str = "watchdog: act on it, then start it again with run_in_background: true (make watchdog); or, rightly idle, make watchdog-stop REASON=\"<why, two words or more>\"";

fn reply(stdout: String, stderr: String, code: i32) -> Reply {
    Reply {
        stdout,
        stderr,
        code,
    }
}

/// The knobs from `env`: every, idle, act.
fn knobs(env: &dyn Fn(&str) -> Option<String>) -> Result<(f64, f64, f64), String> {
    Ok((
        runner::knob(env, EVERY_KNOB, EVERY_S)?,
        runner::knob(env, IDLE_KNOB, IDLE_S)?,
        runner::knob(env, ACT_KNOB, ACT_S)?,
    ))
}

/// `l7r-gate lane watchdog` (`make watchdog`): the watch over `common` with the live readers, under its lock - a second refused
/// (exit 2), a knob that is no number refused (exit 2), a line it could not write an error (exit 1); its lines printed, exit 0.
#[must_use]
pub fn cli(common: &Path, env: &dyn Fn(&str) -> Option<String>) -> Reply {
    let (every_s, idle_s, orphan_s) = match knobs(env).and_then(|(e, i, _)| {
        Ok((
            e,
            i,
            runner::knob(env, orphan::ORPHAN_KNOB, orphan::ORPHAN_S)?,
        ))
    }) {
        Ok(k) => k,
        Err(e) => return reply(String::new(), e, 2),
    };
    let lock = l7r_shared::lane_wake::dir(common).join(l7r_shared::lane_wake::WATCHDOG_LOCK);
    let _held = match l7r_shared::tool::flock_within(&lock, 0.0) {
        Ok(Some(f)) => f,
        Ok(None) => {
            let why = format!(
                "watchdog: one already runs for this clone (its lock {} is held) - it wakes the session; start no second\n",
                lock.display()
            );
            return reply(String::new(), why, 2);
        }
        Err(e) => {
            return reply(
                String::new(),
                format!("watchdog: {}: {e}\n", lock.display()),
                1,
            )
        }
    };
    let transcript = find::transcript(
        env("HOME").as_deref(),
        env("CLAUDE_CODE_SESSION_ID").as_deref(),
    );
    let events = events_dir(common);
    let live = find::Live {
        common,
        events: &events,
        transcript: transcript.as_deref(),
    };
    let now = crate::hold::now;
    let readers = find::Readers {
        due: &|| live.due(now()),
        free_pick: &|| crate::wake::offer::free_pick(common),
        dispatch: &|| live.dispatch(),
        stall: &|| live.stall(now()),
        open: &|| l7r_shared::owed_due::open_ids(common),
        busy: &|| live.busy(),
        orphans: &|| live.orphans(now(), orphan_s, Path::new("/proc")),
        lane: &|| {
            crate::wake::owing(common, now(), &|| {
                crate::wake::quiet::alive(common, Path::new("/proc"))
            })
        },
    };
    let w = Watch {
        common,
        every_s,
        idle_s,
        now: &now,
        sleep: &|s| std::thread::sleep(std::time::Duration::from_secs_f64(s.max(0.0))),
        find: &|| find::find(&readers),
        active: &|| find::last_write(transcript.as_deref()),
        take: &|| crate::wake::take_owing(common),
        heal: &|| {
            let at = (now(), orphan_s, Path::new("/proc"));
            live.heal(at, &heal::clean, &|t| release(common, t))
        },
    };
    lines_reply(watch(&w))
}

/// The tree `t` holds freed as `make builder-tree-release T=<its tasks> F=<its feature>` frees it, from `common`'s coordinator tree
/// (477 T547, [`heal`]).
fn release(common: &Path, t: &l7r_shared::builder_pool::Tree) -> Reply {
    let args = ["release".to_owned(), t.tasks.join(","), t.feature.clone()];
    let coordinator = l7r_shared::layout::Layout::from_common(common).coordinator();
    l7r_gate_task::builder_tree::cli(&args, &coordinator)
}

/// A watch's or a report's lines printed, exit 0; its error, exit 1.
fn lines_reply(got: Result<Vec<String>, String>) -> Reply {
    match got {
        Ok(lines) => {
            let mut out = String::new();
            for l in lines {
                let _ = writeln!(out, "{l}");
            }
            reply(out, String::new(), 0)
        }
        Err(e) => reply(String::new(), format!("{e}\n"), 1),
    }
}

/// `l7r-gate lane watchdog stop` (`make watchdog-stop REASON=`): the session's reason for being idle recorded at `now`; a running
/// watchdog ends at its next check. A reason of fewer than two words refused (exit 2).
#[must_use]
pub fn stop(common: &Path, reason: Option<&str>, now: f64) -> Reply {
    let why = reason.unwrap_or_default().trim();
    if !l7r_shared::escape::enough(why) {
        let said = "watchdog: give the reason the session is rightly idle: make watchdog-stop REASON=\"<why, two words or more>\"\n";
        return reply(String::new(), said.to_owned(), 2);
    }
    let line = json!({"utc": stamp(now), "t": now, "event": "stop", "reason": why});
    lines_reply(record(common, &line).map(|()| {
        vec![format!(
            "watchdog: stop recorded ({why}); a running watchdog ends at its next check"
        )]
    }))
}

/// `l7r-gate lane watchdog report` (`make watchdog-report`): [`judge::report`] over the log at `now`, the window its knob's.
#[must_use]
pub fn report_cli(common: &Path, env: &dyn Fn(&str) -> Option<String>, now: f64) -> Reply {
    match knobs(env) {
        Ok((_, _, act_s)) => {
            lines_reply(Ok(judge::report(common, &events_dir(common), act_s, now)))
        }
        Err(e) => reply(String::new(), e, 2),
    }
}

#[cfg(test)]
mod tests;
