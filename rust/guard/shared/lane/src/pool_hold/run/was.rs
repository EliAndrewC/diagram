// PROCESS: `POOL_TREES_KEPT_BUSY.run_list`
// The priority's list as it stood before a change of it, a line of the pool's log, so that a list ended or changed by mistake can be
// put back from there. Both writers of a list ask it: the standing priority's file's ([`super::write_file`]) and the run list's
// ([`super::super::write_run`]). WHY: on 2026-12-23 one `make prioritize` ended a priority of 118 tasks, and no log held its names.

use std::io::Write as _;
use std::path::Path;

use karo_text::names::POOL_LOG;
use serde_json::json;

// The event of the line, in the pool's log.
pub const EVENT: &str = "priority";

// The list `kind` (`standing`, or the `run` list's own) about to turn from `was` to `now` at `utc`: its names before, `was`, and
// those of them that joined as follow-ups, appended to the pool's log under `common`; nothing where the names stay as they are.
//
// # Errors
// The log's path and the write's error: a list that cannot be kept is not changed.
pub fn kept(
    common: &Path,
    kind: &str,
    (was, joined): (&[String], &[String]),
    now: &[String],
    utc: &str,
) -> Result<(), String> {
    if was == now {
        return Ok(());
    }
    let joined: Vec<&String> = joined.iter().filter(|j| was.contains(j)).collect();
    let line = json!({"utc": utc, "event": EVENT, "list": kind, "was": was, "joined": joined});
    let log = common.join(POOL_LOG);
    std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&log)
        .and_then(|mut f| f.write_all(format!("{line}\n").as_bytes()))
        .map_err(|e| format!("{}: {e}", log.display()))
}

#[cfg(test)]
mod tests;
