// PROCESS: `POOL_TREES_KEPT_BUSY.parked_batch_still_dispatches`
// A batch parked on its error, while the runner goes on giving out tasks. Where the clone's `run-dispatch` knob is `runner`, the
// sweeps that start the run list's builders run inside the runner's process (`rust/gate/crates/lane_dispatch/src/dispatch/run.rs`),
// so a runner that ended on a batch's error would start no builder until somebody mended that batch. There a failed resume or step
// parks the batch instead: one [`PARKED`] line names the error, no step runs while it stands, and the idle clock is held.
//
// The batch is taken up again, with an [`UNPARKED`] line and the resume a start would run, when `make lane-start` asks it of the
// live runner ([`ask`], by a file that names its pid) or when the coordinator's `HEAD` or `staging` has moved since the park
// ([`unpark`]). Such a move is likely to bring the fix. That these two refs decide is a choice, not a measurement; the run list
// waits on the same two before it tries a failed task again.
//
// The session is told once ([`park`]). A step that stopped on an `owed` line of its own has told it already; any other error gets
// an `owed` line here. A log that cannot be written still ends the runner, as everywhere else.
//
// At the knob's default, `session`, the runner starts no builder, so an error ends it and its supervisor may restart it.

use std::path::{Path, PathBuf};

use serde_json::json;

use crate::log;

// The `move` lines by which a batch is parked and taken up, and their reading, stand in `karo_gate_lane_base`, because `make
// lane-wait` reads them too.
pub use karo_gate_lane_base::lines::{parked_in, PARKED, UNPARKED};
// The `why` of the `owed` line [`park`] writes for an error that no `owed` line has said.
pub const WHY: &str = "parked";
// The request file that `make lane-start` leaves for a live runner with a parked batch, in the lane's directory.
pub const RESUME: &str = "resume.request";
// The `why` of an [`UNPARKED`] line where `make lane-start` asked.
pub const ASKED: &str = "make lane-start";
// The `why` of an [`UNPARKED`] line where the coordinator's `HEAD` or `staging` moved.
pub const MOVED: &str = "the coordinator's HEAD or staging moved";

// The resume request's path under `common`.
#[must_use]
pub fn resume_path(common: &Path) -> PathBuf {
    common.join(log::DIR).join(RESUME)
}

// Whether the runner of `common` parks a failed step and lives on: it does where it starts the run list's builders.
#[must_use]
pub fn parks(common: &Path) -> bool {
    karo_lane::tiers::run_dispatches(common)
}

// Parks the batch on error `e`: the [`PARKED`] line of the runner `pid`, and an `owed` line where none says `e` already. It returns
// `heads`, which [`unpark`] later compares.
//
// # Errors
//
// A line that could not be written.
pub fn park(common: &Path, pid: u32, e: &str, heads: String) -> Result<String, String> {
    let at = karo_gate_core::record::repo::utc_now();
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

// Why the parked batch is taken up now, its [`UNPARKED`] line written: a request that names `pid`, which is removed here, or
// `heads` that differ from `parked_at`, the ones it was parked at. None where it stays parked.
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
        &karo_gate_core::record::repo::utc_now(),
        "move",
        &json!({"move": UNPARKED, "pid": pid, "why": why}),
    )?;
    Ok(Some(why))
}

// `make lane-start` where the runner `pid` lives already: the request [`unpark`] reads is written, and the line for the start to
// add returned. None where that runner has no batch parked.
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
