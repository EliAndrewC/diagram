// A BATCH PARKED ON ITS ERROR, THE RUNNER DISPATCHING ON (499 T39; the GM 2026-12-20: "Are we able to structurally fix the
// scheduler to be able to run in this mode?"): where the clone's `run-dispatch` knob is `runner`, a resume or a batch step that
// fails no longer ends the runner - its run-list sweeps ride its process (`lane_dispatch/src/dispatch/run.rs`'s `with_beside`),
// so a stopped runner started no builder. The batch is PARKED instead: one [`PARKED`] line names the error, the loop steps no
// batch while it stands and the runner lives on for its sweeps, its idle clock held. The batch is taken up again ([`UNPARKED`],
// then the resume a start would run) where `make lane-start` asks it of the live runner ([`ask`]: a request file naming its pid,
// as the stop's) or where the coordinator's `HEAD` or `staging` moved since the park ([`unpark`]: a filing, the cause's likely
// fix - `lane_dispatch`'s `heads`, the run list's back-off reading).
//
// THE SESSION IS TOLD ONCE ([`park`]): a step that stopped on its own `owed` line (`lane_batch/src/run/attempt.rs`'s `stopped`,
// its text the error) has said it; any other error is written as an `owed` line of its own ([`WHY`]). A failure to write the
// log still ends the runner, as every other log error does.
//
// WHY: on 2026-12-20 lane-628's first pass refused at attempts 4 to 17 (spec-lint on a row naming no change); each refusal ended
// the runner, its supervisor restarted it three times (20:55:30Z, 20:58:51Z, 21:02:49Z) and gave up at 21:07:09Z, and no builder
// was started for hours - the session ran a stand-in script briefing `make builder-next`'s picks every 120 s.
//
// LABELS: the heads that take a parked batch up are a decision (unmeasured), the run list's back-off's own; at the knob's
// default `session` the runner dispatches nothing and an error ends it as before, its supervisor's to restart.

use std::path::{Path, PathBuf};

use serde_json::{json, Value};

use crate::log;

// The `move` line a parked batch's error is written by (a `move` of the lane's log, `lane_dispatch/src/moves.rs`, so no new
// event is owed `data-model.md`).
pub const PARKED: &str = "parked";
// The `move` line a parked batch is taken up again by.
pub const UNPARKED: &str = "unparked";
// The `why` of the `owed` line [`park`] writes for an error no `owed` line said.
pub const WHY: &str = "parked";
// The request file `make lane-start` writes for a live runner's parked batch, under the lane's directory.
pub const RESUME: &str = "resume.request";
// The `why` of an [`UNPARKED`] line `make lane-start` asked.
pub const ASKED: &str = "make lane-start";
// The `why` of an [`UNPARKED`] line where the heads moved.
pub const MOVED: &str = "the coordinator's HEAD or staging moved";

// The resume request's path under `common`.
#[must_use]
pub fn resume_path(common: &Path) -> PathBuf {
    common.join(log::DIR).join(RESUME)
}

// Whether the runner of `common` parks a failed step rather than ending: the run list is its to dispatch.
#[must_use]
pub fn parks(common: &Path) -> bool {
    l7r_lane::tiers::run_dispatches(common)
}

// The batch parked on error `e` by the runner of `pid`: its [`PARKED`] line, and an `owed` line where no `owed` line already says
// `e`. Returns `heads`, the reading [`unpark`] compares.
//
// # Errors
//
// A line that could not be written.
pub fn park(common: &Path, pid: u32, e: &str, heads: String) -> Result<String, String> {
    let at = l7r_gate_core::record::repo::utc_now();
    let said = log::read(common)
        .iter()
        .any(|l| l["event"] == "owed" && l["line"].as_str() == Some(e));
    if !said {
        let line = format!("lane: the runner (pid {pid}) parked its batch on an error - no batch lands until it is taken up, builders are still dispatched; make lane-start takes it up, as does a move of the coordinator's HEAD or staging: {e}");
        log::append(common, &at, "owed", &json!({"why": WHY, "line": line}))?;
    }
    log::append(
        common,
        &at,
        "move",
        &json!({"move": PARKED, "pid": pid, "why": format!("error: {e}")}),
    )?;
    Ok(heads)
}

// Why the batch the runner of `pid` parked at `parked_at` (the heads then) is taken up now, `heads` the reading now: a
// `make lane-start` request naming `pid` (taken), else heads that moved; none otherwise. The [`UNPARKED`] line written.
//
// # Errors
//
// A line that could not be written.
pub fn unpark(
    common: &Path,
    pid: u32,
    parked_at: &str,
    heads: &str,
) -> Result<Option<&'static str>, String> {
    let path = resume_path(common);
    let asked = std::fs::read_to_string(&path).is_ok_and(|t| t.trim() == pid.to_string());
    if asked {
        let _ = std::fs::remove_file(&path);
    }
    let why = if asked {
        ASKED
    } else if heads != parked_at {
        MOVED
    } else {
        return Ok(None);
    };
    log::append(
        common,
        &l7r_gate_core::record::repo::utc_now(),
        "move",
        &json!({"move": UNPARKED, "pid": pid, "why": why}),
    )?;
    Ok(Some(why))
}

// Whether the runner of `pid` has a batch parked in `lines`: its newest [`PARKED`] line after its newest `start` with no
// [`UNPARKED`] after it.
#[must_use]
pub fn parked_in(lines: &[Value], pid: u32) -> bool {
    lines
        .iter()
        .rev()
        .filter(|l| l["pid"] == pid && l["batch"].is_null())
        .find(|l| l["event"] == "start" || [PARKED, UNPARKED].iter().any(|m| l["move"] == *m))
        .is_some_and(|l| l["move"] == PARKED)
}

// `make lane-start` over the live runner `pid`: where it has a batch parked, the request [`unpark`] reads written and the line
// the start adds said; none otherwise.
#[must_use]
pub fn ask(common: &Path, pid: u32) -> Option<String> {
    if !parked_in(&log::read(common), pid) {
        return None;
    }
    let path = resume_path(common);
    Some(match std::fs::write(&path, pid.to_string()) {
        Ok(()) => "lane: its parked batch is taken up at its next poll\n".to_owned(),
        Err(e) => format!(
            "lane: its parked batch could not be asked up: {}: {e}\n",
            path.display()
        ),
    })
}
