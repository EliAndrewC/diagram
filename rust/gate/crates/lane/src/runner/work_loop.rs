// THE RUNNER'S LOOP (461 T12; moved whole out of `runner.rs` by 489 T08, which took that file past the 1,000-line bar): [`work`],
// from the runner's `start` line to its `stop` line, and [`awaits_session`], the open batch's wait on the session that holds its
// idle clock. The module's doc in `runner.rs` says the runner whole.

use std::collections::BTreeSet;
use std::path::Path;

use serde_json::json;

use super::{moved_stop, remaining, requested, stop_path, Run, HELD};
use crate::log::{self, Batch};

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
    let mut parked = l7r_shared::validation::off(common);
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
    if let Some(b) = open {
        match (run.resume)(&b, &remaining(&b, &BTreeSet::new())) {
            Err(e) if crate::runner::run::park::parked(&e) => return held(),
            r => r.map_err(fail)?,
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
        let off = l7r_shared::validation::off(common);
        let back = (!off && std::mem::take(&mut parked))
            .then(last_open)
            .flatten();
        parked |= off;
        if let Some(b) = back {
            (run.resume)(&b, &remaining(&b, &BTreeSet::new())).map_err(fail)?;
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
        let stepped = match (run.step)() {
            Err(e) if crate::runner::run::park::parked(&e) => return held(),
            r => r.map_err(fail)?,
        };
        if stepped || awaits_session(common) || run_builder {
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
