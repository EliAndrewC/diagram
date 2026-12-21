// EACH STOP GUARD'S SECONDS, A ROW EACH (477 T258): every guard that decides a `Stop` or `SubagentStop` leaves one row of
// `stop-timing.tsv` in the guard log's directory (`log::dir`) - the UTC second, the event, the guard, its seconds, the session id and
// its directory, tab-separated - so a guard grown slow shows without a hand measurement. WHY: T249 found pool-idle-hooks at 22-60 s
// a Stop against 1.2 s for the other six only by timing each guard by hand.
//
// A SLOW GUARD OF ANY OTHER EVENT, A ROW TOO (477 T284): every event's guards are timed, and a guard of a `PreToolUse`, a prompt or
// any other event leaves its row in the same file at or past [`SLOW_SECS`] alone (a prompt its [`TOTAL`] too, 501 T08). WHY: a
// `git commit`'s `PreToolUse` took 9-14 s (the GM, 2026-12-09) and no row named the two guards that spent it -
// feature-approval-hooks reading the whole 763 MB transcript (4.2-6.9 s) and ledger-hooks rebuilding a stale gate (up to 49.9 s) -
// found only by timing each guard by hand. A row for every guard of every tool call would be some 60 rows a call; the slow ones
// are the ones read.
//
// A suite's run (`L7R_MESSAGE_CORPUS` named, `tests/hooks/hookrun.sh`) leaves none: not every suite names its own guard log, and its
// rows beside a session's would read as the session's Stops. A row that cannot be written is dropped: timing never costs the Stop
// its answer.
// GUARD_EDIT_OK: 477 T258 - a new operation: each Stop guard's seconds recorded, no guard's decision changed
// GUARD_EDIT_OK: 477 T284 - a slow guard of any event recorded too, no guard's decision changed

use std::fmt::Write as _;
use std::io::Write;
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

// The rows' file, in the guard log's directory beside its `.json` entries, which its readers glob alone.
pub const FILE: &str = "stop-timing.tsv";

// Past this size the file is moved to `stop-timing.1.tsv` (the one before it dropped) before the next rows are written: about 7
// rows of 100 bytes a Stop, so some 5,000 Stops a file.
// PROCESS: GUESS - a knob: enough to compare a guard over days, small to read.
// GUARD_EDIT_OK: feature 477 T249 - ROLL_BYTES' process citation, check-process-idents red on staging
pub const ROLL_BYTES: u64 = 4 << 20;

// A guard of an event other than a Stop keeps its row at or past this many seconds (477 T284): over the plain call's whole hook
// (0.1-0.4 s a Bash, measured 2026-12-09), so a row says a guard costs the call a wait its caller feels.
// PROCESS: GUESS - a knob: low enough to name a guard before it reaches T284's seconds, high enough that a call writes none.
// GUARD_EDIT_OK: 477 T284 - SLOW_SECS, the bar for another event's row, with its process citation
pub const SLOW_SECS: f64 = 1.0;

// The events whose every guard keeps its row (477 T258).
const STOPS: [&str; 2] = ["Stop", "SubagentStop"];

// GUARD_EDIT_OK: 501 T08 - adding an operation: each prompt's total row, its slow guards' rows kept as before
// EACH PROMPT'S WHOLE TIME, A ROW (501 T08): a prompt (`UserPromptSubmit`) keeps its [`TOTAL`] row on every call, beside its guards'
// rows at or past [`SLOW_SECS`], so its count and p90 can be read from the file. WHY: after 494 T93 the prompt hook still felt slow,
// and its 189 slow guard rows (2026-12-20T05:00Z to 12-21 13:40Z, median 1.72 s, p90 3.79 s) could not say how many prompts there
// were or how long a whole call took.
const WHOLE: [&str; 3] = ["Stop", "SubagentStop", "UserPromptSubmit"];

// A GUARD'S OWN PARTS, A ROW EACH TOO (477 T627): a guard times the parts of its decision with [`part`], and each part leaves a row
// beside the guard's own, named `<guard>/<part>` and kept by the same rule. WHY: on 2026-12-16 the coordinator's Stop took 14.3 s
// median and 59.8 s at most (167 Stops), pool-idle-hooks 2.2 s median and 34.2 s p90 of it, and its one row could not say which of
// its reads - the queue, the lane's logs, the transcript, the process table - spent them.
// GUARD_EDIT_OK: 477 T627 - a new operation: a guard's parts timed as rows of their own, no decision changed
thread_local! {
    // The parts [`part`] timed since [`parts`] last took them, in the order they ended.
    // PROCESS: NONE - a buffer between a guard's decision and the run that records its rows.
    static PARTS: std::cell::RefCell<Vec<(&'static str, f64)>> = const { std::cell::RefCell::new(Vec::new()) };
}

// Run `f`, the part of a guard's decision named `name`, and keep its seconds for the run to record after the guard's own row.
pub fn part<T>(name: &'static str, f: impl FnOnce() -> T) -> T {
    let began = std::time::Instant::now();
    let out = f();
    let took = began.elapsed().as_secs_f64();
    PARTS.with(|p| p.borrow_mut().push((name, took)));
    out
}

// The parts timed since the last call, taken: a guard's own, asked after its decision.
#[must_use]
pub fn parts() -> Vec<(&'static str, f64)> {
    PARTS.with(|p| std::mem::take(&mut *p.borrow_mut()))
}

// Whether this run's guards are timed: every event's, outside a suite's run.
#[must_use]
pub fn timed() -> bool {
    l7r_base::env::opt("L7R_MESSAGE_CORPUS").is_none()
}

// GUARD_EDIT_OK: 477 T648 - adding an operation: each Stop's total row beside its guards', against the one-second budget
// THE STOP'S WHOLE NON-LLM WORK IN ONE SECOND (the GM, 2026-12-16, 477 request.md "the Stop hooks under one second": "all of our
// non-LLM stop hook work restricted to, in total, being under a second"): every Stop entry together, this guard's and the user-level
// hooks' - the bar `stop_budget`'s test holds this guard's Stop to, as a process of its own. A Stop check that dispatches an LLM
// (none does, 477 T627) would have a budget of its own.
// PROCESS: NONE - the GM's figure, not a knob.
pub const STOP_BUDGET_SECS: f64 = 1.0;

// The row that ends a Stop's rows (and a prompt's, 501 T08), its guards' seconds summed (477 T648): each turn end's whole time in one row, read against
// [`STOP_BUDGET_SECS`], where its guards' rows had to be added by hand. A part's row (`<guard>/<part>`) is within its guard's and
// counts once.
pub const TOTAL: &str = "(all)";

// The rows `event` keeps of `timings`: a Stop's every guard, another event's at or past [`SLOW_SECS`], and a Stop's or a prompt's
// [`TOTAL`] of every guard timed (501 T08).
fn kept<'a>(event: &str, timings: &[(&'a str, f64)]) -> Vec<(&'a str, f64)> {
    let mut out: Vec<(&'a str, f64)> = timings
        .iter()
        .filter(|(_, took)| STOPS.contains(&event) || *took >= SLOW_SECS)
        .copied()
        .collect();
    if WHOLE.contains(&event) && !timings.is_empty() {
        let guards = timings.iter().filter(|(name, _)| !name.contains('/'));
        out.push((TOTAL, guards.map(|(_, took)| took).sum()));
    }
    out
}

// Append one row a guard of `timings` (its name and seconds) that `event` keeps ([`kept`]) for `session`, in the guard log's
// directory.
pub fn record(event: &str, session: &l7r_base::session::Session, timings: &[(&str, f64)]) {
    let timings = kept(event, timings);
    if timings.is_empty() {
        return;
    }
    // a test build's rows go to the crate's shared test log where the test names none, never a session's
    #[cfg(any(test, feature = "test-env"))]
    l7r_base::log::quiet();
    write_rows(
        &l7r_base::log::dir(),
        &rows(event, session, &timings, SystemTime::now()),
    );
}

// The rows' text, one line a guard.
fn rows(
    event: &str,
    session: &l7r_base::session::Session,
    timings: &[(&str, f64)],
    now: SystemTime,
) -> String {
    let secs = now.duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs());
    let (y, mo, d, h, mi, s) = l7r_base::log::civil(secs);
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

// `text` appended to `dir`'s file in one write (two Stops never interleave within a row), the file rolled first past
// [`ROLL_BYTES`].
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
