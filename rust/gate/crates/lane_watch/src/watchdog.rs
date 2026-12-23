// PROCESS: `COORDINATOR_KEPT_AWAKE.watchdog_idle_wake`
// PROCESS: `POOL_TREES_KEPT_BUSY.wake_elsewhere`
// PROCESS: `COORDINATOR_KEPT_AWAKE.lane_wait_running`
//
// THE COORDINATOR WATCHDOG (477 T398, RN-188; the GM's ask of 2026-12-12 in 477's request: a mechanical background check of
// the Stop hooks' conditions that wakes the session when nothing is happening): `make watchdog`, run by the coordinator with
// `run_in_background: true`, checks every [`EVERY_S`] the conditions its Stop hooks hold a stop over ([`find`]) and exits with
// the ones that hold - its exit's notice wakes the session - but only where the session has also been inactive [`IDLE_S`] (its
// transcript's last write), so it never wakes the session for something it has already begun; a check with nothing found, or a
// session at work, wakes nothing. Each start, wake and stop is one line of `l7r-lane/watchdog.jsonl` (its time, the conditions and
// the idle seconds), and `make watchdog-report` ([`judge`]) prints the share of wakes the session acted on within [`ACT_S`], so the
// knobs are tuned from figures. A session rightly idle says why with `make watchdog-stop REASON=`, recorded; the running watchdog
// ends at its next check. A held tree whose run-list builder ended with its report written and nothing left in it is freed by
// the watch itself, a `release` line, and the watch goes on; one whose end owed the session is left to that end's own line
// ([`heal`], 477 T547). One a clone: its lock ([`l7r_lane::lane_wake::WATCHDOG_LOCK`]) refuses a second, and the pool-idle
// Stop's unwoken rule (477 T385) reads the lock as a wake source.
//
// ONE WAKE-UP A SESSION (477 T548): the watch also steps `make lane-wait`'s own wait each [`crate::wake::WAIT_POLL_S`]
// (`crate::wake::step`) - the lines it writes (a dead runner, a stall, the heartbeat) written and the lines it wakes on (the
// lane's owed lines, an owed item come due, a handout served again, a pick offered, the lane drained) a wake of kind
// [`find::LANE`] at once, the session idle or not, as the wait woke it - so no lane-wait runs beside it, and the `Watchdog` entry
// of the session's `Stop` (`l7r-guard --watchdog-start`, 477 T515) starts it again after each wake or death. WHY: two wake-ups
// fired for the same lane line and were restarted apart, and a dead lane-wait's record held the pool-idle Stop quiet (477 T543).
// A DECISION: the lane's lines wake at once, as the wait woke on them, not after [`IDLE_S`] as 477 T494's finding did - a wake the
// wait gave and the watch held could be lost to a busy session's next prompt, which takes the same lines. WHY (the watch): on 2026-12-11 the coordinator sat idle about 16 hours with
// work owed and nothing to wake it, and on 2026-12-12 it owed an act whose condition already held (477 request.md).
//
// THE STAND-IN (502 T36, `l7r_lane::lane_wake::watchdog`): one the stall watchdog starts while no session's own runs
// ([`Watch::unattended`]) has no session to wake, so it takes no lane line, asks what stands past its bound ([`find::standing`]),
// writes each finding as an `owed` line of the lane's log and watches on, until a session's own asks for its lock ([`take`]).

use std::fmt::Write as _;
use std::path::Path;

use l7r_gate_core::Reply;
use l7r_lane::lane_wake::watchdog as state;
use serde_json::{json, Value};

use crate::dispatch::run::refused;
use crate::locks;

pub mod find;
pub mod heal;
pub mod judge;
pub mod orphan;
pub mod pick;
pub mod progress;
pub mod stall;
pub mod still;

pub use find::Finding;
// The log and its lines, which the guards read too (502 T36).
pub use state::{lines, record};

// GUESS knob (`LANE_WATCHDOG_S`, 477 T398): the seconds between two checks. About a minute, as the GM asked on 2026-12-12
// (477's request); each check reads the owed list, the pool, the lane's log and a walk of the ranking - well under a second, a
// GUESS (unmeasured).
// PROCESS: GUESS
pub const EVERY_S: f64 = 60.0;
// The knob's variable.
pub const EVERY_KNOB: &str = "LANE_WATCHDOG_S";
// GUESS knob (`LANE_WATCHDOG_IDLE_S`, 477 T398): how long the session must have written nothing to its transcript before a
// finding wakes it. A minute, within the range of 30 s to two minutes the GM gave on 2026-12-12 (477's request): a turn at work
// writes a line at each tool call, so a minute's silence is a session stopped, or one waiting on a long call.
// PROCESS: GUESS
pub const IDLE_S: f64 = 60.0;
// The knob's variable.
pub const IDLE_KNOB: &str = "LANE_WATCHDOG_IDLE_S";
// GUESS knob (`LANE_WATCHDOG_ACT_S`, 477 T398): the window after a wake in which an act of the session's makes the wake correct
// (`judge`). Ten minutes: a brief, a dispatch or a closed owed item follows a wake within a few turns.
// PROCESS: GUESS
pub const ACT_S: f64 = 600.0;
// The knob's variable.
pub const ACT_KNOB: &str = "LANE_WATCHDOG_ACT_S";
// GUESS: how long a session's own watchdog waits for the stall watchdog's stand-in to give its lock over (502 T36): several of the
// stand-in's polls ([`crate::wake::WAIT_POLL_S`], 5 s) and one of its checks.
// PROCESS: GUESS
const HANDOVER_S: f64 = 30.0;

// One watch, its seams handed in so a test drives it.
pub struct Watch<'a> {
    pub common: &'a Path,
    // The seconds between two steps of the wait ([`Self::lane`]), at most [`Self::every_s`].
    pub poll_s: f64,
    pub every_s: f64,
    pub idle_s: f64,
    pub now: &'a dyn Fn() -> f64,
    pub sleep: &'a dyn Fn(f64),
    // The conditions that hold now.
    pub find: &'a dyn Fn() -> Vec<Finding>,
    // The session's last activity, epoch seconds; none where it cannot be read (then any finding wakes).
    pub active: &'a dyn Fn() -> Option<f64>,
    // One step of the wait (477 T548, `crate::wake::step::Waiter::step`): the lines it wakes on, where it wakes.
    pub lane: &'a dyn Fn() -> Result<Option<Vec<String>>, String>,
    // The trees freed this check, one line each ([`heal`], 477 T547): each check's, whether the session is idle or not.
    pub heal: &'a dyn Fn() -> Vec<Value>,
    // Whether this is the stall watchdog's stand-in, which wakes no session (502 T36).
    pub unattended: bool,
}

// The clone's event logs' directory: where the coordinator's tree writes them (`event_log_hooks::log_path`).
fn events_dir(common: &Path) -> std::path::PathBuf {
    let log = l7r_base::layout::log_path(&crate::git::pool_tree(common), "");
    log.parent().unwrap_or(common).to_path_buf()
}

// `t`'s stamp, `YYYY-MM-DDTHH:MM:SSZ`.
#[must_use]
pub fn stamp(t: f64) -> String {
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "epoch seconds"
    )]
    l7r_lane::owed_due::stamp(t as u64)
}

// The reason of a stop recorded at or after `since`, where one is.
fn stopped_since(common: &Path, since: f64) -> Option<String> {
    lines(common)
        .into_iter()
        .filter(|l| l["event"] == "stop" && l["t"].as_f64().is_some_and(|t| t >= since))
        .find_map(|l| l["reason"].as_str().map(str::to_owned))
}

// Whether the stand-in started at `since` was asked for its lock since ([`state::ATTEND`]).
fn asked_since(common: &Path, since: f64) -> bool {
    lines(common)
        .iter()
        .any(|l| l["event"] == state::ATTEND && l["t"].as_f64().is_some_and(|t| t >= since))
}

// What the stand-in found at `now`: a wake's line of the log, marked the stand-in's, so the hour's repeat is counted from it; and an
// `owed` line of the lane's log each, which the coordinator's next prompt or its own watchdog says.
fn hand_on(common: &Path, now: f64, found: &[Finding]) -> Result<(), String> {
    record(
        common,
        &json!({"utc": stamp(now), "t": now, "event": "wake", (state::UNATTENDED): true, "found": said(found)}),
    )?;
    for f in found {
        let line = format!("lane: {}", f.line);
        l7r_lane::lane_log::write::append(common, &stamp(now), "owed", &json!({"line": line}))?;
    }
    Ok(())
}

// Findings as the log's line holds them.
fn said(found: &[Finding]) -> Vec<Value> {
    found
        .iter()
        .map(|f| json!({"kind": f.kind, "line": f.line, "evidence": f.evidence}))
        .collect()
}

// The watch: a start line, then a step of the wait every `poll_s` and a check every `every_s` until a stop recorded since the start
// ends it (its line), the wait's step wakes - its lines said at once ([`find::LANE`], 477 T548) - or a finding holds with the
// session inactive `idle_s` - its wake line recorded, the findings' lines and the restart said. Each check first frees the trees
// that mend themselves (`heal`, a `release` line each), waking no one.
//
// # Errors
// A line of the log, or of the lane's log by the wait's step, cannot be written.
pub fn watch(w: &Watch) -> Result<Vec<String>, String> {
    let started = (w.now)();
    let mut start = json!({"utc": stamp(started), "t": started, "event": "start"});
    if w.unattended {
        start[state::UNATTENDED] = json!(true);
    }
    record(w.common, &start)?;
    let mut checked = started;
    // 485 T163: the step's lines that owe nothing, held while no line beside them owes
    let mut held: Vec<String> = Vec::new();
    loop {
        (w.sleep)(w.poll_s);
        let now = (w.now)();
        if let Some(why) = stopped_since(w.common, started) {
            return Ok(vec![format!("watchdog: stopped ({why})")]);
        }
        if w.unattended && asked_since(w.common, started) {
            return Ok(vec![
                "watchdog: stopped (a session's own watchdog takes over)".to_owned(),
            ]);
        }
        let idle = || (w.active)().map(|t| (now - t).max(0.0));
        // 477 T570: a runner's stop restating a line a wake already said wakes no one, the watch going on
        let fresh = (w.lane)()?.map(|got| unsaid(w.common, got));
        // 485 T163: a step left with only its summary of lines owing nothing (its owing line dropped above as said) wakes no one;
        // the summary is said ahead of the next line that owes
        let (info, owes): (Vec<String>, Vec<String>) = fresh
            .unwrap_or_default()
            .into_iter()
            .partition(|l| l.starts_with(INFO_HEAD));
        held.extend(info);
        if !owes.is_empty() {
            let lines: Vec<String> = std::mem::take(&mut held).into_iter().chain(owes).collect();
            let line = lines.join("\n");
            let said =
                [json!({"kind": find::LANE, "line": line, "evidence": {"lines": lines.len()}})];
            record(
                w.common,
                &json!({"utc": stamp(now), "t": now, "event": "wake", "idle_s": idle(), "found": said}),
            )?;
            // 477 T558: the lines open `lane:`, so a `watchdog: ` line names them ahead, and a read of those lines alone is
            // never the restart alone
            let opening = format!(
                "watchdog: woke on the lane's owed line(s) - the {} below, each opening \"lane:\"",
                lines.len()
            );
            return Ok([opening]
                .into_iter()
                .chain(lines)
                .chain([RESTART.to_owned()])
                .collect());
        }
        if now - checked < w.every_s {
            continue;
        }
        checked = now;
        // 477 T547: what mends itself is mended, recorded, and the watch goes on
        for freed in (w.heal)() {
            let mut line = json!({"utc": stamp(now), "t": now, "event": heal::EVENT});
            for (k, v) in freed.as_object().into_iter().flatten() {
                line[k] = v.clone();
            }
            record(w.common, &line)?;
        }
        let found = (w.find)();
        let idle = idle();
        if found.is_empty() || idle.is_some_and(|i| i < w.idle_s) {
            continue;
        }
        if w.unattended {
            hand_on(w.common, now, &found)?;
            continue;
        }
        record(
            w.common,
            &json!({"utc": stamp(now), "t": now, "event": "wake", "idle_s": idle, "found": said(&found)}),
        )?;
        let mut out: Vec<String> = found.into_iter().map(|f| f.line).collect();
        // 485 T163: the held lines owing nothing said with it, never dropped
        out.append(&mut held);
        out.push(RESTART.to_owned());
        return Ok(out);
    }
}

// `got`, the wait's step's lines, less each runner stop restating a line a wake of this log already said ([`find::LANE`]): the
// runner stopped on its own `owed` line stops with that line as its error (`crate::wake::step::restated`), and a watchdog started
// again after waking on the line would say it twice (477 T570: lane-508's plan-gate refusal at 13:27:37Z, its stop at 13:28:18Z
// 2026-12-15). A stop whose line the prompt took first is still said (464 T67): no wake holds it.
fn unsaid(common: &Path, got: Vec<String>) -> Vec<String> {
    let log = lines(common);
    let said = |owed: &str| {
        log.iter()
            .filter(|l| l["event"] == "wake")
            .flat_map(|l| l["found"].as_array().into_iter().flatten())
            .filter(|f| f["kind"] == find::LANE)
            .any(|f| {
                f["line"]
                    .as_str()
                    .unwrap_or_default()
                    .lines()
                    .any(|x| x == owed)
            })
    };
    got.into_iter()
        .filter(|l| !crate::wake::step::restated(l).is_some_and(said))
        .collect()
}

// The head of the wait's step's one line summing the lines that owe nothing (`l7r_lane::lane_wake::wake_lines`, 485 T163).
pub const INFO_HEAD: &str = "lane: meanwhile, owing nothing: ";

// The wake's last line: what the session does next.
pub const RESTART: &str = "watchdog: act on it - this turn's end starts it again (the Stop's watchdog entry); or, rightly idle, make watchdog-stop REASON=\"<why, two words or more>\"";

fn reply(stdout: String, stderr: String, code: i32) -> Reply {
    Reply {
        stdout,
        stderr,
        code,
    }
}

// The knobs from `env`: every, idle, act.
fn knobs(env: &dyn Fn(&str) -> Option<String>) -> Result<(f64, f64, f64), String> {
    Ok((
        locks::knob(env, EVERY_KNOB, EVERY_S)?,
        locks::knob(env, IDLE_KNOB, IDLE_S)?,
        locks::knob(env, ACT_KNOB, ACT_S)?,
    ))
}

// The lane's stalls under `common` at `at` (477 T617, [`stall`]) and its progress (501 T34, [`progress`]), each past its bound and
// not said this period by the watchdog's log.
fn lane_stalls(
    common: &Path,
    env: &dyn Fn(&str) -> Option<String>,
    at: f64,
    bounds: &stall::Bounds,
    progressed: &progress::Bounds,
) -> Vec<Finding> {
    let log = lines(common);
    let mut found = stall::stalls(&stall::read(common, at, bounds.queued_s), &log, at, bounds);
    let attempts = l7r_base::names::lane_dir(common).join(crate::ask::ATTEMPTS);
    found.extend(progress::found(
        &progress::live::read(common, Path::new("/proc")),
        &log,
        at,
        progressed,
        &progress::Reads {
            attempt: &|id| progress::live::attempt(&attempts, id),
            built: &|tier, since| progress::live::built(common, env, tier, since),
        },
    ));
    found
}

// The watchdog's lock under `common`, taken for a session's own or the stall watchdog's stand-in (`unattended`); the refusal where
// another watch holds it. A session's own that finds the stand-in holding it asks for it and waits up to `wait` seconds (502 T36).
fn take(common: &Path, unattended: bool, wait: f64) -> Result<std::fs::File, Reply> {
    let lock = l7r_base::names::lane_dir(common).join(l7r_lane::lane_wake::WATCHDOG_LOCK);
    let failed = |e: String| reply(String::new(), format!("{e}\n"), 1);
    let mut got = l7r_base::tool::flock_within(&lock, 0.0);
    if matches!(got, Ok(None)) && !unattended && state::unattended(common) {
        let now = crate::hold::now();
        let ask = json!({"utc": stamp(now), "t": now, "event": state::ATTEND});
        record(common, &ask).map_err(failed)?;
        got = l7r_base::tool::flock_within(&lock, wait);
    }
    match got {
        Ok(Some(f)) => Ok(f),
        Ok(None) => {
            let why = format!(
                "watchdog: one already runs for this clone (its lock {} is held) - it wakes the session; start no second\n",
                lock.display()
            );
            Err(reply(String::new(), why, 2))
        }
        Err(e) => Err(failed(format!("watchdog: {}: {e}", lock.display()))),
    }
}

// `l7r-gate lane watchdog` (`make watchdog`): the watch over `common` with the live readers, under its lock - a second refused
// (exit 2), a knob that is no number refused (exit 2), a line it could not write an error (exit 1); its lines printed, exit 0.
#[must_use]
pub fn cli(common: &Path, env: &dyn Fn(&str) -> Option<String>) -> Reply {
    let (every_s, idle_s, orphan_s, still_s, free_s, bounds) =
        match knobs(env).and_then(|(e, i, _)| {
            Ok((
                e,
                i,
                locks::knob(env, orphan::ORPHAN_KNOB, orphan::ORPHAN_S)?,
                locks::knob(env, still::STILL_KNOB, still::STILL_S)?,
                locks::knob(env, refused::FREE_KNOB, refused::FREE_S)?,
                stall::Bounds::of(env)?,
            ))
        }) {
            Ok(k) => k,
            Err(e) => return reply(String::new(), e, 2),
        };
    let progressed = match progress::Bounds::of(env, bounds.again_s) {
        Ok(b) => b,
        Err(e) => return reply(String::new(), e, 2),
    };
    let unattended = env(state::UNATTENDED_VAR).is_some_and(|v| !v.trim().is_empty());
    let _held = match take(common, unattended, HANDOVER_S) {
        Ok(f) => f,
        Err(r) => return r,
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
        free_pick: &|| live.pick(&crate::offer::free_pick(common), now(), free_s),
        dispatch: &|| live.dispatch(),
        open: &|| l7r_lane::owed_due::open_ids(common),
        busy: &|| live.busy(),
        orphans: &|| live.orphans(now(), orphan_s, Path::new("/proc")),
        // 501 T34: an orphan's hold named with its report's STATE line
        state: &|t| orphan::state(common, t),
        // 489 T78: the sessions' commands that stand still, once and then hourly
        still: &|| {
            let home = env("HOME");
            still::still(
                common,
                Path::new("/proc"),
                (now(), still_s),
                &lines(common),
                &|sid| find::transcript(home.as_deref(), Some(sid)),
            )
        },
        // 477 T750: a recorded lane hold is a deliberate stop
        held: &|| l7r_lane::deliberate::held(common),
        // 477 T617: the stalls the lane's records show; 501 T34: and its progress - once and then hourly
        stalls: &|| lane_stalls(common, env, now(), &bounds, &progressed),
    };
    // 477 T548: the wait `make lane-wait` waits by, stepped by the watch
    let got = crate::wake::live(common, env, &mut |wait| {
        let waiter = std::cell::RefCell::new(crate::wake::step::Waiter::start(wait));
        let w = Watch {
            common,
            poll_s: wait.poll_s.min(every_s),
            every_s,
            idle_s,
            now: &now,
            sleep: &|s| std::thread::sleep(std::time::Duration::from_secs_f64(s.max(0.0))),
            find: &|| {
                if unattended {
                    find::standing(&readers)
                } else {
                    find::find(&readers)
                }
            },
            active: &|| find::last_write(transcript.as_deref()),
            // the stand-in takes none of the lane's lines: they stay the session's to read
            lane: &|| {
                if unattended {
                    return Ok(None);
                }
                waiter.borrow_mut().step(wait)
            },
            heal: &|| {
                let at = (now(), orphan_s, Path::new("/proc"));
                live.heal(at, &heal::clean, &release)
            },
            unattended,
        };
        watch(&w)
    });
    match got {
        Ok(watched) => lines_reply(watched),
        Err(e) => reply(String::new(), e, 2),
    }
}

// The tree `t` holds freed as `make builder-tree-release T=<its tasks> F=<its feature>` frees it, from `common`'s coordinator tree
// (477 T547, [`heal`]).
#[must_use]
pub fn release(common: &Path, t: &l7r_base::builder_pool::Tree) -> Reply {
    let args = ["release".to_owned(), t.tasks.join(","), t.feature.clone()];
    let coordinator = l7r_base::layout::Layout::from_common(common).coordinator();
    l7r_gate_task_tree::builder_tree::cli(&args, &coordinator)
}

// A watch's or a report's lines printed, exit 0; its error, exit 1.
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

// `l7r-gate lane watchdog stop` (`make watchdog-stop REASON=`): the session's reason for being idle recorded at `now`; a running
// watchdog ends at its next check. A reason of fewer than two words refused (exit 2).
#[must_use]
// PROCESS: `COORDINATOR_KEPT_AWAKE.watchdog_idle_wake`
pub fn stop(common: &Path, reason: Option<&str>, now: f64) -> Reply {
    let why = reason.unwrap_or_default().trim();
    if !l7r_base::escape::enough(why) {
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

// `l7r-gate lane watchdog report` (`make watchdog-report`): [`judge::report`] over the log at `now`, the window its knob's.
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
