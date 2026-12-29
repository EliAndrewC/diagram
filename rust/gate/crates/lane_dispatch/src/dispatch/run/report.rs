// PROCESS: LANE_AGENT_ENDED_BY_RUNNER.done_work_ends_it
// WHETHER A RUN-LIST BUILDER IS FINISHED, read from its report, the pool's log and its own `make`s, for the reap of one that
// outlives its report ([`super::outlived`]). A report on file is not enough: some builders write a draft while their checks still
// run, and ending one then throws its work away.
//
// Finished ([`finished`]) is a task handed in from the builder's tree since its dispatch, or a report that says it stops
// ([`stops`]): its STATE says `not met`, `refused:` or `conflict:` with a reason after it, or `stopped before building`, or it gives
// its light task to a Rust builder ([`asks::gives_back`]), and neither its CHECKS nor its COMMIT is still open. Any other report is a draft and ends nothing; a builder that has gone quiet,
// or lives on past its final message, is ended by `super::super::silent` or `super::super::finished`.
//
// A live `make` of the builder's ([`checking`]) holds that end until it has run [`CHECKING_S`]. It is found under the builder or
// standing in its tree with its marker, since a check goes on without the call that started it. Past that bound it holds nothing,
// and even a draft's builder is ended ([`OVERDUE`]), the check with it ([`super::outlived`]): left running, the check would be
// the hung run that the next builder's same command waits on.

use std::path::Path;

use serde_json::Value;

use super::stop::ours;
use super::{asks, lives, started_at, ENDED_BY_RUNNER};
use crate::dispatch::builder::{descendants, signal, Target, FIELD, SIGTERM};
use crate::dispatch::{finished, reap, silent};
use crate::moves;

// GUESS knob: the seconds a live `make` of the builder's holds its end. Of 1,638 `make builder-checks` runs, waits for build
// slots included, the median took 58 s and 99% at most 1,637 s; six took over an hour and one (5,692 s) longer than this bound.
// PROCESS: LANE_AGENT_ENDED_BY_RUNNER.own_make_holds_end
pub const CHECKING_S: f64 = 5400.0;
// The `why` of the `reap` move of a builder whose report is a draft and whose check is past [`CHECKING_S`].
pub const OVERDUE: &str = "its check runs past its bound";
// The words such a builder's end line adds (`super::ended`).
pub const ENDED_OVERDUE: &str = "its check ran past its bound and the runner ended both";

// What the builder's own live `make`s say of it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Checking {
    // None runs.
    No,
    // One runs, inside the bound: it waits.
    Waits,
    // Each that runs is past the bound.
    Overdue,
}

// Whether the builder of dispatch line `d`, whose report reads `report`, is finished by the module's rule; `pool` is the pool's
// log.
#[must_use]
pub fn finished(pool: &[Value], d: &Value, report: &str) -> bool {
    since(pool, d, &["done"]) || stops(report)
}

// Whether `pool` holds one of `events` for the tree of dispatch line `d` since its builder started.
fn since(pool: &[Value], d: &Value, events: &[&str]) -> bool {
    let start = started_at(d);
    pool.iter().any(|l| {
        l["event"].as_str().is_some_and(|e| events.contains(&e))
            && l["tree"] == d[FIELD]
            && l["utc"]
                .as_str()
                .and_then(karo_os::iso::parse)
                .is_some_and(|t| t >= start)
    })
}

// Whether the task of dispatch line `d` is off its builder's hands by `pool`, whatever words `report` has for it: handed in or withdrawn
// since the builder started, its STATE naming nothing `not met`. Two builders of 2026-12-28 (S1976, S863) wrote `STOP POINT met` with
// no `handed in`, asked nothing, and each woke the desk all the same.
// PROCESS: COORDINATOR_KEPT_AWAKE.woken_only_to_act
#[must_use]
pub fn closed(pool: &[Value], d: &Value, report: &str) -> bool {
    since(pool, d, &["done", "withdrawn"])
        && !field(report, "STATE:").to_lowercase().contains("not met")
}

// Whether report `text` says its builder stops, by the module's rule.
#[must_use]
pub fn stops(text: &str) -> bool {
    let state = field(text, "STATE:").to_lowercase();
    let reasoned = ["not met", "refused:", "conflict:"].iter().any(|w| {
        state
            .split_once(w)
            .is_some_and(|(_, why)| why.chars().any(char::is_alphanumeric))
    });
    (reasoned || state.contains("stopped before building") || asks::gives_back(text))
        && !open(field(text, "CHECKS:"))
        && !open(field(text, "COMMIT:"))
}

// The words of the field `name` in report `text`: those on its heading's line, or where that is blank the next line with any; ""
// for none.
fn field<'a>(text: &'a str, name: &str) -> &'a str {
    let mut lines = text.lines().map(str::trim);
    let own = lines.find_map(|l| l.strip_prefix(name)).unwrap_or_default();
    if own.trim().is_empty() {
        lines.find(|l| !l.is_empty()).unwrap_or_default()
    } else {
        own
    }
}

// The words the end line of the builder whose output is `out` adds where the runner ended it, by its `reap` moves among `lines`: for its
// silence, on its final message, past its bound with a check still running, or past its report ([`super::outlived`]); else none.
pub(super) fn reaped(lines: &[Value], out: &str) -> String {
    let by_runner = |why: Option<&str>| {
        lines.iter().any(|l| {
            l["event"] == moves::MOVE
                && l["move"] == reap::REAP
                && l["agent_log"] == out
                && why.is_none_or(|w| l["why"] == w)
        })
    };
    let said = if silent::reaped_silent(lines, out) {
        silent::ENDED_SILENT
    } else if by_runner(Some(finished::FINAL)) {
        finished::ENDED_FINAL
    } else if by_runner(Some(OVERDUE)) {
        ENDED_OVERDUE
    } else if by_runner(None) {
        ENDED_BY_RUNNER
    } else {
        return String::new();
    };
    format!("; {said}")
}

// Whether a field's words say it is still to be filled: its first word is `open` or ends in `pending`, or it holds a template's
// `@@` or `still running`. These are the words found in builders' drafts.
fn open(words: &str) -> bool {
    let words = words.to_lowercase();
    let first = words
        .split(|c: char| !(c.is_alphanumeric() || c == '_'))
        .find(|w| !w.is_empty())
        .unwrap_or_default();
    first == "open"
        || first.ends_with("pending")
        || words.contains("@@")
        || words.contains("still running")
}

// What the live `make`s of dispatch line `d`'s builder say at `clock` (epoch seconds), read from `proc`. Only the outermost are
// asked, since a recipe's own `make` runs inside one of them.
#[must_use]
pub fn checking(proc: &Path, d: &Value, clock: f64) -> Checking {
    let pid = d["pid"].as_u64().and_then(|p| u32::try_from(p).ok());
    let pid = pid.filter(|_| lives(proc, d));
    let makes: Vec<u32> = ours(proc, pid, at(d))
        .into_iter()
        .filter(|p| is_make(proc, *p))
        .collect();
    let inner: Vec<u32> = makes.iter().flat_map(|p| descendants(proc, *p)).collect();
    let mut found = Checking::No;
    for p in makes.iter().filter(|p| !inner.contains(p)) {
        match began(proc, *p) {
            Some(t) if clock - t >= CHECKING_S => found = Checking::Overdue,
            // one that ended while it was read holds nothing
            None => {}
            Some(_) => return Checking::Waits,
        }
    }
    found
}

// Sends TERM to the live checks of dispatch line `d`'s builder that stand in its tree: they run under no process of the
// builder's, so they outlive it.
pub(super) fn end_checks(proc: &Path, d: &Value) {
    let left: Vec<Target> = ours(proc, None, at(d))
        .into_iter()
        .map(Target::Process)
        .collect();
    signal(&left, SIGTERM);
}

// The tree and the marker of dispatch line `d`'s builder.
fn at(d: &Value) -> (&Path, &str) {
    let text = |k: &str| d[k].as_str().unwrap_or_default();
    (Path::new(text(FIELD)), text("marker"))
}

// Whether process `pid` under `proc` is a `make`, by its command line's first word.
fn is_make(proc: &Path, pid: u32) -> bool {
    let cmd = std::fs::read(proc.join(pid.to_string()).join("cmdline")).unwrap_or_default();
    let first = cmd.split(|b| *b == 0).next().unwrap_or_default();
    Path::new(String::from_utf8_lossy(first).as_ref()).ends_with("make")
}

// When process `pid` under `proc` began, in epoch seconds: the host's boot time plus the process's start, which `/proc` gives in
// ticks of 1/100 s since the boot.
fn began(proc: &Path, pid: u32) -> Option<f64> {
    let boot = std::fs::read_to_string(proc.join("stat")).ok()?;
    let boot = boot.lines().find_map(|l| l.strip_prefix("btime "))?;
    let stat = std::fs::read_to_string(proc.join(pid.to_string()).join("stat")).ok()?;
    let (_, rest) = stat.rsplit_once(')')?;
    let ticks: f64 = rest.split_whitespace().nth(19)?.parse().ok()?;
    Some(boot.trim().parse::<f64>().ok()? + ticks / 100.0)
}
