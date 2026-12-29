// The seconds each guard takes, a row each in `stop-timing.tsv` in the guard log's directory (`log::dir`), so that a guard grown
// slow shows without anyone timing it by hand. A row holds the UTC second, the event, the guard, its seconds, the session id,
// its directory and the tool of a tool's event, tab-separated. An event and its tool fix which guards run, so the watchdog can count a
// guard's runs from the event logs, quick ones too, which leave no row here.
//
// Every guard that decides a `Stop` or `SubagentStop` leaves its row. A guard of any other event leaves one only at or past
// [`SLOW_SECS`], since a row for every guard of every tool call would be dozens a call and only the slow ones are read. A Stop
// and a prompt also leave a [`TOTAL`].
//
// A suite's run, known by `KARO_MESSAGE_CORPUS`, leaves none: not every suite names a guard log of its own, and its rows would
// read as a session's Stops. A row that cannot be written is dropped, so that timing never costs a Stop its answer.

use std::fmt::Write as _;
use std::io::Write;
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

// The file of the rows, in the guard log's directory. The readers of the log's own entries there glob for `.json` alone.
pub const FILE: &str = karo_text::names::STOP_TIMING;

// Past this size the file is moved to `stop-timing.1.tsv`, over the one before it, before the next rows are written. At about 100
// bytes a row it holds some 120,000. A file has to last a day or more, so that the one before it still covers a guard grown slow since:
// 4 MiB lasted 13.7 and 14.6 hours on the two days to 2026-12-25, so this is about 41 hours of such a day.
// The size is a guess, a day and what a busier one needs; the watchdog reads only the end of the file.
// PROCESS: STOP_HOOKS_TIME_BUDGET.guard_seconds_kept
pub const ROLL_BYTES: u64 = 12 << 20;

// A guard of an event other than a Stop keeps its row at or past this many seconds. The whole hook of a plain Bash call was
// measured at 0.1 to 0.4 seconds, so a row says that a guard costs the call a wait its caller feels.
// The figure is a guess, low enough to name a guard before its wait is a long one and high enough that an ordinary call writes none.
// PROCESS: STOP_HOOKS_TIME_BUDGET.guard_seconds_kept
pub const SLOW_SECS: f64 = 1.0;

// Of a call past [`SLOW_SECS`] in all, a guard or a part keeps its row at or past this many seconds, so that a wait spread over several
// is still named. A guess, a tenth of the bar: a row under it says nothing of where the second went.
// PROCESS: STOP_HOOKS_TIME_BUDGET.guard_seconds_kept
pub const ROW_SECS: f64 = 0.1;

// The events whose every guard keeps its row.
// PROCESS: STOP_HOOKS_TIME_BUDGET.guard_seconds_kept
const STOPS: [&str; 2] = ["Stop", "SubagentStop"];

// The events that keep a [`TOTAL`] row on every call. A prompt is one of them although its fast guards keep no row, so that the
// number of prompts and the time a whole one takes can be read from the file.
// PROCESS: STOP_HOOKS_TIME_BUDGET.whole_time_kept
const WHOLE: [&str; 3] = ["Stop", "SubagentStop", "UserPromptSubmit"];

// A guard's own parts leave a row each too: a guard times the parts of its decision with [`part`], and each leaves a row named
// `<guard>/<part>` beside the guard's own, kept by the same rule. One row for a guard with several slow reads cannot say which of
// them spent the time.
thread_local! {
    // The parts [`part`] timed since [`parts`] last took them, in the order they ended.
    // PROCESS: NONE - a buffer between a guard's decision and the run that records its rows.
    static PARTS: std::cell::RefCell<Vec<(&'static str, f64)>> = const { std::cell::RefCell::new(Vec::new()) };
}

// Runs `f`, the part of a guard's decision named `name`, and keeps its seconds for the run to record after the guard's own row.
pub fn part<T>(name: &'static str, f: impl FnOnce() -> T) -> T {
    let began = std::time::Instant::now();
    let out = f();
    let took = began.elapsed().as_secs_f64();
    PARTS.with(|p| p.borrow_mut().push((name, took)));
    out
}

// Takes the parts timed since the last call. Asked right after a guard's decision, they are that guard's own.
#[must_use]
pub fn parts() -> Vec<(&'static str, f64)> {
    PARTS.with(|p| std::mem::take(&mut *p.borrow_mut()))
}

// Whether this run's guards are timed: those of every event are, except in a suite's run.
#[must_use]
pub fn timed() -> bool {
    karo_text::env::opt("KARO_MESSAGE_CORPUS").is_none()
}

// What all the Stop work that asks no LLM may take in total: every Stop entry together, this guard's and the user-level hooks'.
// The test of `stop_budget` holds this guard's Stop to it, run as a process of its own and by hand alone. A Stop check that
// dispatched an LLM would need a budget of its own; none does. It is a set figure, not a knob.
// PROCESS: STOP_HOOKS_TIME_BUDGET.stop_under_a_second
// PROCESS: STOP_HOOKS_TIME_BUDGET.llm_check_apart
pub const STOP_BUDGET_SECS: f64 = 1.0;

// The name of the row that ends the rows of a Stop or a prompt, its guards' seconds summed, so that the whole time is read
// against [`STOP_BUDGET_SECS`] without adding up rows. A part's row (`<guard>/<part>`) is within its guard's and is not added
// again.
// PROCESS: STOP_HOOKS_TIME_BUDGET.whole_time_kept
pub const TOTAL: &str = "(all)";

// The rows of `timings` that `event` keeps: every guard of a Stop, those at or past [`SLOW_SECS`] of another event, or at or
// past [`ROW_SECS`] where the event took that long in all, and the
// [`TOTAL`] of every guard timed for a Stop or a prompt.
// A program's run ([`super::judged`]) has parts alone, and so no [`TOTAL`].
fn kept<'a>(event: &str, timings: &[(&'a str, f64)]) -> Vec<(&'a str, f64)> {
    let guards = timings.iter().filter(|(name, _)| !name.contains('/'));
    let total: f64 = guards.map(|(_, took)| took).sum();
    let bar = match () {
        () if STOPS.contains(&event) => 0.0,
        () if total >= SLOW_SECS => ROW_SECS,
        () => SLOW_SECS,
    };
    let mut out: Vec<(&'a str, f64)> = timings
        .iter()
        .filter(|(_, took)| *took >= bar)
        .copied()
        .collect();
    if WHOLE.contains(&event) && timings.iter().any(|(name, _)| !name.contains('/')) {
        out.push((TOTAL, total));
    }
    out
}

// Appends one row for each guard of `timings` (its name and seconds) that `event` keeps ([`kept`]) for `session`, in the guard
// log's directory.
pub fn record(
    (event, tool): (&str, &str),
    session: &karo_os::session::Session,
    timings: &[(&str, f64)],
) {
    let timings = kept(event, timings);
    if timings.is_empty() {
        return;
    }
    // a test's rows go to the crate's shared test log where the test names none, never to a session's
    karo_os::log::quiet();
    write_rows(
        &karo_os::log::dir(),
        &rows((event, tool), session, &timings, SystemTime::now()),
    );
}

// The text of the rows, one line a guard.
fn rows(
    (event, tool): (&str, &str),
    session: &karo_os::session::Session,
    timings: &[(&str, f64)],
    now: SystemTime,
) -> String {
    let secs = now.duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs());
    let (y, mo, d, h, mi, s) = karo_os::log::civil(secs);
    let utc = format!("{y:04}-{mo:02}-{d:02}T{h:02}:{mi:02}:{s:02}Z");
    let clean = |t: &str| t.replace(['\t', '\n'], " ");
    let (id, cwd, tool) = (clean(&session.id), clean(&session.cwd), clean(tool));
    let mut text = String::new();
    for (guard, took) in timings {
        // writing to a String cannot fail
        let _ = writeln!(
            text,
            "{utc}\t{event}\t{guard}\t{took:.3}\t{id}\t{cwd}\t{tool}"
        );
    }
    text
}

// Appends `text` to the file in `dir`, which is rolled first once it is past [`ROLL_BYTES`]. It is one write, so that two Stops
// never interleave within a row.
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
