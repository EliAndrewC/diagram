// WHETHER A RUN-LIST BUILDER IS FINISHED, read from its report, the pool's log and its own `make`s (497 T22), for the reap of one that
// outlives its report ([`super::outlived`]). WHY: that reap took any report on file for the builder's last step. 497 T07's wrote its
// report while its checks ran and was ended twice on 2026-12-19 (22:08:07Z and 22:40:50Z), a new builder starting over each time;
// of the 22 reaps `its report is written` to that day, six ended a draft (496 T28, 495 T22, 494 T83, 494 T63 and 497 T07 twice).
//
// FINISHED ([`finished`]) is a task handed in from the builder's tree since its dispatch, or a report that says it stops ([`stops`]):
// its STATE `not met`, `refused:` or `conflict:` with a reason after it, or `stopped before building`, and neither its CHECKS nor its
// COMMIT still open. Any other report is a draft and ends nothing: its builder, gone quiet or past its final message, is
// `super::super::silent`'s and `super::super::finished`'s to end.
//
// A LIVE `make` OF THE BUILDER'S ([`checking`]), under it or standing in its tree with its marker (a check goes on without its call, 489
// T68), holds that end until it has run [`CHECKING_S`]. Past that bound it holds nothing, and a draft's builder is ended too
// ([`OVERDUE`]), the check with it ([`super::outlived`]): the next builder's same ask would follow the same hung run.

use std::path::Path;

use serde_json::Value;

use super::stop::ours;
use super::{lives, started_at};
use crate::dispatch::builder::{descendants, signal, Target, FIELD, SIGTERM};

// GUESS knob: the seconds a live `make` of the builder's holds its end. Of the 1,638 `make builder-checks` runs read to their end in
// the builders' transcripts of 2026-12-12 to 12-19, its waits for build slots included, the median took 58 s, 99% at most 1,637 s,
// six over an hour and one over this bound (5,692 s).
// PROCESS: GUESS
pub const CHECKING_S: f64 = 5400.0;
// Why a builder whose report is a draft and whose check is past [`CHECKING_S`] is reaped, its `reap` move's `why`.
pub const OVERDUE: &str = "its check runs past its bound";
// The words its end's line adds (`super::ended`).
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

// Whether the builder of dispatch line `d`, its report's text `report`, is finished by `pool`, the pool's log (the module's doc).
#[must_use]
pub fn finished(pool: &[Value], d: &Value, report: &str) -> bool {
    let since = started_at(d);
    let handed = pool.iter().any(|l| {
        l["event"] == "done"
            && l["tree"] == d[FIELD]
            && l["utc"]
                .as_str()
                .and_then(l7r_base::iso::parse)
                .is_some_and(|t| t >= since)
    });
    handed || stops(report)
}

// Whether report `text` says its builder stops (the module's doc).
#[must_use]
pub fn stops(text: &str) -> bool {
    let state = field(text, "STATE:").to_lowercase();
    let reasoned = ["not met", "refused:", "conflict:"].iter().any(|w| {
        state
            .split_once(w)
            .is_some_and(|(_, why)| why.chars().any(char::is_alphanumeric))
    });
    (reasoned || state.contains("stopped before building"))
        && !open(field(text, "CHECKS:"))
        && !open(field(text, "COMMIT:"))
}

// The words of `name`'s field in report `text`: its heading's own, or where it stands blank the next line with any; "" for none.
fn field<'a>(text: &'a str, name: &str) -> &'a str {
    let mut lines = text.lines().map(str::trim);
    let own = lines.find_map(|l| l.strip_prefix(name)).unwrap_or_default();
    if own.trim().is_empty() {
        lines.find(|l| !l.is_empty()).unwrap_or_default()
    } else {
        own
    }
}

// Whether a field's words say it is still to be filled: `open` or a word ending `pending` first, a template's `@@`, or a run `still
// running` - the drafts' own words.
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

// What the live `make`s of dispatch line `d`'s builder say at `clock` (epoch seconds), read from `proc`: the outermost of each, a
// recipe's own `make` running inside it.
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
            // one that ended as it was read is none
            None => {}
            Some(_) => return Checking::Waits,
        }
    }
    found
}

// The live checks of dispatch line `d`'s builder that stand in its tree sent TERM: under no process of the builder's, they outlive it.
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

// When process `pid` under `proc` began, epoch seconds: the host's boot and the process's start, in ticks of 1/100 s since it.
fn began(proc: &Path, pid: u32) -> Option<f64> {
    let boot = std::fs::read_to_string(proc.join("stat")).ok()?;
    let boot = boot.lines().find_map(|l| l.strip_prefix("btime "))?;
    let stat = std::fs::read_to_string(proc.join(pid.to_string()).join("stat")).ok()?;
    let (_, rest) = stat.rsplit_once(')')?;
    let ticks: f64 = rest.split_whitespace().nth(19)?.parse().ok()?;
    Some(boot.trim().parse::<f64>().ok()? + ticks / 100.0)
}
