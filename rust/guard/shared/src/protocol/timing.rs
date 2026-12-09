//! EACH STOP GUARD'S SECONDS, A ROW EACH (477 T258): every guard that decides a `Stop` or `SubagentStop` leaves one row of
//! `stop-timing.tsv` in the guard log's directory (`log::dir`) - the UTC second, the event, the guard, its seconds, the session id and
//! its directory, tab-separated - so a guard grown slow shows without a hand measurement. WHY: T249 found pool-idle-hooks at 22-60 s
//! a Stop against 1.2 s for the other six only by timing each guard by hand.
//!
//! A suite's run (`L7R_MESSAGE_CORPUS` named, `tests/hooks/hookrun.sh`) leaves none: not every suite names its own guard log, and its
//! rows beside a session's would read as the session's Stops. A row that cannot be written is dropped: timing never costs the Stop
//! its answer.
// GUARD_EDIT_OK: 477 T258 - a new operation: each Stop guard's seconds recorded, no guard's decision changed

use std::fmt::Write as _;
use std::io::Write;
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

/// The rows' file, in the guard log's directory beside its `.json` entries, which its readers glob alone.
pub const FILE: &str = "stop-timing.tsv";

/// Past this size the file is moved to `stop-timing.1.tsv` (the one before it dropped) before the next rows are written: about 7
/// rows of 100 bytes a Stop, so some 5,000 Stops a file.
/// PROCESS: GUESS - a knob: enough to compare a guard over days, small to read.
// GUARD_EDIT_OK: feature 477 T249 - ROLL_BYTES' process citation, check-process-idents red on staging
pub const ROLL_BYTES: u64 = 4 << 20;

/// Whether `event` is timed: a Stop's and a subagent's Stop's guards, outside a suite's run.
#[must_use]
pub fn timed(event: &str) -> bool {
    ["Stop", "SubagentStop"].contains(&event) && crate::env::opt("L7R_MESSAGE_CORPUS").is_none()
}

/// Append one row a guard of `timings` (its name and seconds) for `event` of `session`, in the guard log's directory.
pub fn record(event: &str, session: &crate::session::Session, timings: &[(&str, f64)]) {
    if timings.is_empty() {
        return;
    }
    // a test build's rows go to the crate's shared test log where the test names none, never a session's
    #[cfg(any(test, feature = "test-env"))]
    crate::log::quiet();
    write_rows(
        &crate::log::dir(),
        &rows(event, session, timings, SystemTime::now()),
    );
}

/// The rows' text, one line a guard.
fn rows(
    event: &str,
    session: &crate::session::Session,
    timings: &[(&str, f64)],
    now: SystemTime,
) -> String {
    let secs = now.duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs());
    let (y, mo, d, h, mi, s) = crate::log::civil(secs);
    let utc = format!("{y:04}-{mo:02}-{d:02}T{h:02}:{mi:02}:{s:02}Z");
    let clean = |t: &str| t.replace(['\t', '\n'], " ");
    let (id, cwd) = (clean(&session.id), clean(&session.cwd));
    let mut text = String::new();
    for (guard, took) in timings {
        // writing to a String cannot fail
        let _ = writeln!(text, "{utc}\t{event}\t{guard}\t{took:.3}\t{id}\t{cwd}");
    }
    text
}

/// `text` appended to `dir`'s file in one write (two Stops never interleave within a row), the file rolled first past
/// [`ROLL_BYTES`].
fn write_rows(dir: &Path, text: &str) {
    let path = dir.join(FILE);
    if std::fs::metadata(&path).is_ok_and(|m| m.len() > ROLL_BYTES) {
        let _ = std::fs::rename(&path, dir.join("stop-timing.1.tsv"));
    }
    let _ = std::fs::create_dir_all(dir);
    if let Ok(mut f) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&path)
    {
        let _ = f.write_all(text.as_bytes());
    }
}

#[cfg(test)]
mod tests;
