//! EACH STOP GUARD'S SECONDS, A ROW EACH (477 T258): every guard that decides a `Stop` or `SubagentStop` leaves one row of
//! `stop-timing.tsv` in the guard log's directory (`log::dir`) - the UTC second, the event, the guard, its seconds, the session id and
//! its directory, tab-separated - so a guard grown slow shows without a hand measurement. WHY: T249 found pool-idle-hooks at 22-60 s
//! a Stop against 1.2 s for the other six only by timing each guard by hand.
//!
//! A SLOW GUARD OF ANY OTHER EVENT, A ROW TOO (477 T284): every event's guards are timed, and a guard of a `PreToolUse`, a prompt or
//! any other event leaves its row in the same file at or past [`SLOW_SECS`] alone. WHY: a `git commit`'s `PreToolUse` took 9-14 s
//! (the GM, 2026-12-09) and no row named the two guards that spent it - feature-approval-hooks reading the whole 763 MB transcript
//! (4.2-6.9 s) and ledger-hooks rebuilding a stale gate (up to 49.9 s) - found only by timing each guard by hand. A row for every
//! guard of every tool call would be some 60 rows a call; the slow ones are the ones read.
//!
//! A suite's run (`L7R_MESSAGE_CORPUS` named, `tests/hooks/hookrun.sh`) leaves none: not every suite names its own guard log, and its
//! rows beside a session's would read as the session's Stops. A row that cannot be written is dropped: timing never costs the Stop
//! its answer.
// GUARD_EDIT_OK: 477 T258 - a new operation: each Stop guard's seconds recorded, no guard's decision changed
// GUARD_EDIT_OK: 477 T284 - a slow guard of any event recorded too, no guard's decision changed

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

/// A guard of an event other than a Stop keeps its row at or past this many seconds (477 T284): over the plain call's whole hook
/// (0.1-0.4 s a Bash, measured 2026-12-09), so a row says a guard costs the call a wait its caller feels.
/// PROCESS: GUESS - a knob: low enough to name a guard before it reaches T284's seconds, high enough that a call writes none.
// GUARD_EDIT_OK: 477 T284 - SLOW_SECS, the bar for another event's row, with its process citation
pub const SLOW_SECS: f64 = 1.0;

/// The events whose every guard keeps its row (477 T258).
const STOPS: [&str; 2] = ["Stop", "SubagentStop"];

/// Whether this run's guards are timed: every event's, outside a suite's run.
#[must_use]
pub fn timed() -> bool {
    crate::env::opt("L7R_MESSAGE_CORPUS").is_none()
}

/// The rows `event` keeps of `timings`: a Stop's every guard, another event's at or past [`SLOW_SECS`].
fn kept<'a>(event: &str, timings: &[(&'a str, f64)]) -> Vec<(&'a str, f64)> {
    timings
        .iter()
        .filter(|(_, took)| STOPS.contains(&event) || *took >= SLOW_SECS)
        .copied()
        .collect()
}

/// Append one row a guard of `timings` (its name and seconds) that `event` keeps ([`kept`]) for `session`, in the guard log's
/// directory.
pub fn record(event: &str, session: &crate::session::Session, timings: &[(&str, f64)]) {
    let timings = kept(event, timings);
    if timings.is_empty() {
        return;
    }
    // a test build's rows go to the crate's shared test log where the test names none, never a session's
    #[cfg(any(test, feature = "test-env"))]
    crate::log::quiet();
    write_rows(
        &crate::log::dir(),
        &rows(event, session, &timings, SystemTime::now()),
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
