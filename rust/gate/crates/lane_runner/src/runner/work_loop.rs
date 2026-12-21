// THE RUNNER'S LOOP (461 T12; moved whole out of `runner.rs` by 489 T08, which took that file past the 1,000-line bar): [`work`],
// from the runner's `start` line to its `stop` line, and [`awaits_session`], the open batch's wait on the session that holds its
// idle clock. The module's doc in `runner.rs` says the runner whole.

use std::collections::BTreeSet;
use std::path::Path;

use serde_json::json;

use super::parked::{self, park, unpark};
use super::{moved_stop, remaining, requested, stop_path, Run, HELD};
use crate::log::{self, Batch};

// What a resume or a step came to (499 T39, [`parked`]): it went on with its value, the wind-down held it (477 T751), or the batch
// was parked on its error at these heads.
enum Went<T> {
    On(T),
    Held,
    Parked(String),
}

// The resume's or step's result `r` of the runner `pid` read: a wind-down's park held; an error parked where the runner
// dispatches ([`parked::parks`]: `parks`), else the runner's end.
//
// # Errors
//
// The error itself where the runner does not park it, or a line that could not be written.
fn went<T>(common: &Path, pid: u32, parks: bool, r: Result<T, String>) -> Result<Went<T>, String> {
    match r {
        Ok(v) => Ok(Went::On(v)),
        Err(e) if crate::run::park::parked(&e) => Ok(Went::Held),
        Err(e) if parks => {
            park(common, pid, &e, crate::dispatch::run::heads(common)).map(Went::Parked)
        }
        Err(e) => Err(e),
    }
}

// The runner's loop, from its `start` line to its `stop` line: the why it stopped (`idle`, `make lane-stop`).
//
// # Errors
//
// A step or the resume that failed, or a log line that could not be written; the `stop` line names it where it can be written.
pub fn work(run: &mut Run) -> Result<String, String> {
    let (common, pid) = (run.common, run.pid);
    let stamp = || l7r_gate_core::record::repo::utc_now();
    let end = |why: &str| log::append(common, &stamp(), "stop", &json!({"pid": pid, "why": why}));
    let fail = |e: String| {
        let _ = end(&format!("error: {e}"));
        e
    };
    if requested(common).is_some_and(|p| p != pid.to_string()) {
        let _ = std::fs::remove_file(stop_path(common));
    }
    // 489 T08: validation switched off, an open batch is parked, not resumed - the runner runs for the run list's builders alone,
    // and its step takes the batch up once the switch is `on` again
    let last_open = || log::batches(&log::read(common)).pop().filter(Batch::open);
    let mut parked = l7r_lane::validation::off(common);
    let open = last_open().filter(|_| !parked);
    let why = open.as_ref().map_or_else(
        || "make lane-start".to_owned(),
        |b| format!("resume {}", b.id),
    );
    let mut started = json!({"pid": pid, "why": why});
    if !run.built.is_empty() {
        started["built"] = json!(run.built);
    }
    log::append(common, &stamp(), "start", &started)?;
    // 477 T751 (`run::park`): a resume or step parked for the wind-down ends the loop as the hold does, the batch left open
    let held = || end(HELD).map(|()| HELD.to_owned());
    // 499 T39: a batch parked on its error, at these heads - no step runs while it stands, the runner dispatching on
    let parks = parked::parks(common);
    let mut stalled = None;
    if let Some(b) = open {
        if resumed(run, &b, parks, &mut stalled).map_err(fail)? {
            return held();
        }
    }
    if let Some(why) = moved_stop(run, &end)? {
        return Ok(why);
    }
    let mut seen = BTreeSet::new();
    let mut last = (run.now)();
    loop {
        // THE HOLD (461 T152): read between batches, as the stop request is, so the batch in flight finished first
        if crate::hold::standing(common).is_some() {
            end(HELD)?;
            return Ok(HELD.to_owned());
        }
        if requested(common).is_some_and(|p| p == pid.to_string()) {
            let _ = std::fs::remove_file(stop_path(common));
            end("make lane-stop")?;
            return Ok("make lane-stop".to_owned());
        }
        // 489 T08: the switch read each poll - off, a batch open is parked; on again under this runner, the parked batch is resumed
        // here as a start resumes it (the step runs an open batch only by its resume)
        let off = l7r_lane::validation::off(common);
        let back = (!off && std::mem::take(&mut parked))
            .then(last_open)
            .flatten();
        parked |= off;
        // 499 T39: a parked batch taken up (`make lane-start`, the heads moved) is resumed as a start resumes it
        let back = match back {
            Some(b) => Some(b),
            None => taken_up(common, pid, &mut stalled, off).map_err(fail)?,
        };
        if let Some(b) = back {
            stalled = None;
            if resumed(run, &b, parks, &mut stalled).map_err(fail)? {
                return held();
            }
            last = (run.now)();
        }
        let now_on = (run.hand_ins)();
        if !now_on.is_subset(&seen) {
            last = (run.now)();
            seen.extend(now_on);
        }
        // 464 T59: a batch held for the session (its tier review, its fix-up or the fix-up's check) holds the clock, so the reply
        // recorded after LANE_IDLE_S is still taken at the next poll (lane-23 idled out 3600 s after its check was owed, 2026-11-29)
        // 477 T416: a run-list builder the runner started holds the clock too, so its end is read and said
        let run_builder = crate::dispatch::run::in_flight(common, Path::new("/proc"));
        let stepped = if stalled.is_some() {
            false
        } else {
            match went(common, pid, parks, (run.step)()).map_err(fail)? {
                Went::Held => return held(),
                Went::Parked(at) => {
                    stalled = Some(at);
                    false
                }
                Went::On(s) => s,
            }
        };
        // 499 T39: a parked batch holds the clock too - the runner lives on for its sweeps until it is taken up or stopped
        if stepped || awaits_session(common) || run_builder || stalled.is_some() {
            last = (run.now)();
        }
        if let Some(why) = moved_stop(run, &end)? {
            return Ok(why);
        }
        if (run.now)() - last >= run.idle_s {
            end("idle")?;
            return Ok("idle".to_owned());
        }
        (run.sleep)(run.poll_s);
    }
}

// Batch `b` resumed by `run` with the changes its lines leave: true where the wind-down held it; parked on its error where the
// runner parks (`parks`), `stalled` then the heads it parked at.
//
// # Errors
//
// The resume's error where the runner does not park it, or a line that could not be written.
fn resumed(
    run: &mut Run,
    b: &Batch,
    parks: bool,
    stalled: &mut Option<String>,
) -> Result<bool, String> {
    let r = (run.resume)(b, &remaining(b, &BTreeSet::new()));
    match went(run.common, run.pid, parks, r)? {
        Went::Held => Ok(true),
        Went::Parked(at) => {
            *stalled = Some(at);
            Ok(false)
        }
        Went::On(()) => Ok(false),
    }
}

// The open batch the runner `pid` parked at heads `stalled` takes up now ([`unpark`]), `stalled` cleared; none while it stands
// or the switch `validation` is `off` (`off`: its own resume takes the batch up once the switch is `on`).
//
// # Errors
//
// A line that could not be written.
fn taken_up(
    common: &Path,
    pid: u32,
    stalled: &mut Option<String>,
    off: bool,
) -> Result<Option<Batch>, String> {
    let Some(at) = stalled.as_deref().filter(|_| !off) else {
        return Ok(None);
    };
    if unpark(common, pid, at, &crate::dispatch::run::heads(common))?.is_none() {
        return Ok(None);
    }
    *stalled = None;
    Ok(log::batches(&log::read(common)).pop().filter(Batch::open))
}

// Whether the lane's open batch waits on the session ([`log::BatchState::Fixing`], [`log::BatchState::Reviewing`]): read from the log as
// `make lane` reads it, the reply's arrival left to the step that takes it.
fn awaits_session(common: &Path) -> bool {
    log::batches(&log::read(common)).iter().any(|b| {
        b.open()
            && matches!(
                b.state,
                log::BatchState::Fixing | log::BatchState::Reviewing
            )
    })
}
