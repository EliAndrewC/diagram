// The lane runner's loop. What the runner is and why it works as it does is said at the top of `runner.rs`.

use std::collections::BTreeSet;
use std::path::Path;

use serde_json::json;

use super::parked::{self, park, unpark};
use super::{moved_stop, remaining, requested, stop_path, Run, HELD};
use crate::log::{self, Batch};

// What a resume or a step came to.
enum Went<T> {
    On(T),
    Held,
    Parked(String),
}

// Reads the result `r` of a resume or a step. An error that says the batch was parked for a wind-down is [`Went::Held`]. Any other
// error parks the batch where the runner parks (`parks`), and else is the runner's end.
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

// The runner's loop, from its `start` line to its `stop` line. It returns why it stopped.
//
// # Errors
//
// A step or the resume that failed, or a line that could not be written. The `stop` line names the error where it can be written.
pub fn work(run: &mut Run) -> Result<String, String> {
    let (common, pid) = (run.common, run.pid);
    let stamp = || karo_gate_core::record::repo::utc_now();
    let end = |why: &str| log::append(common, &stamp(), "stop", &json!({"pid": pid, "why": why}));
    let fail = |e: String| {
        let _ = end(&format!("error: {e}"));
        e
    };
    if requested(common).is_some_and(|p| p != pid.to_string()) {
        let _ = std::fs::remove_file(stop_path(common));
    }
    // With the `validation` switch off an open batch is left as it stands and not resumed. The runner runs for the run list's
    // builders alone, and takes the batch up once the switch is on again.
    let last_open = || log::batches(&log::read(common)).pop().filter(Batch::open);
    // PROCESS: VALIDATION_STOPS_APART.rest_goes_on
    let mut parked = karo_lane::validation::off(common);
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
    // A resume or step held for a wind-down ends the loop as a hold does, the batch left open.
    let held = || end(HELD).map(|()| HELD.to_owned());
    // `stalled` holds the commits at which a batch was parked on its error; no step runs while it is set.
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
        // The hold is read between batches, as the stop request is, so the batch in flight has finished.
        if crate::hold::standing(common).is_some() {
            end(HELD)?;
            return Ok(HELD.to_owned());
        }
        if requested(common).is_some_and(|p| p == pid.to_string()) {
            let _ = std::fs::remove_file(stop_path(common));
            end("make lane-stop")?;
            return Ok("make lane-stop".to_owned());
        }
        // The switch is read at each poll. When it comes on again, the batch it had parked is resumed here as a start would resume
        // it, because a step runs an open batch only through its resume.
        // PROCESS: VALIDATION_STOPS_APART.batch_parked
        let off = karo_lane::validation::off(common);
        let back = (!off && std::mem::take(&mut parked))
            .then(last_open)
            .flatten();
        parked |= off;
        // A batch parked on its error and now taken up is resumed the same way.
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
        // These hold the idle clock beside a hand-in and a batch run. A batch that waits for the session (its tier review, its
        // fix-up or the fix-up's check) does, so that a reply recorded after `LANE_IDLE_S` is still taken at the next poll. A
        // run-list builder this runner started does, so that its end is read and said.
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
        // So does a batch parked on its error: the runner lives on for its sweeps until the batch is taken up or the runner is
        // stopped.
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

// Resumes batch `b` with the changes its lines leave: true where a wind-down held it. Where it was parked on its error, `stalled`
// is then the commits it was parked at.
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

// The open batch that the runner `pid` had parked at the commits `stalled`, where it is taken up now ([`unpark`]); `stalled` is
// then cleared. None while it stays parked, or while the `validation` switch is off (`off`): the loop takes the batch up itself
// when that switch comes on.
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

// Whether the lane's open batch waits for the session, read from the log as `make lane` reads it. A reply that has arrived is left
// to the step that takes it.
fn awaits_session(common: &Path) -> bool {
    log::batches(&log::read(common)).iter().any(|b| {
        b.open()
            && matches!(
                b.state,
                log::BatchState::Fixing | log::BatchState::Reviewing
            )
    })
}
