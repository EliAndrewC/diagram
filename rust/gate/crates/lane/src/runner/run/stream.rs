//! THE GATE READ AS IT RUNS (feature 468 T18; the GM 2026-12-01: "we have to wait for everything to be finished before beginning
//! work fixing lint errors"). Before it the lane read an attempt only once `make land` ended - attempt 1's gate a median 222 s, at
//! most 435 s (2026-12-01) - so a batch's fix-up builder started after the slowest phase although lint and format answer in seconds.
//!
//! WHILE `make land` RUNS ([`wait`]) the lane reads the attempt every [`EVERY_S`] seconds (the environment's [`KNOB`] over it): the
//! attempt's output so far and the red Phase lines the gate's units have written to the event log since the attempt began - the
//! very record [`crate::attribute::reds`] reads at its end, each unit's line written as it finishes. At the FIRST red that one pass
//! fixes ([`early`]: a crate's red `lint` or `format` line, or a file the cover step lists - never a first-pass row or an owed guard
//! message, which the attempt's end routes by rules of their own), placed on a change of the set, no halving under way and the
//! batch's one fix-up not yet asked, the fix-up is owed AT ONCE ([`super::fixup::early`]): its ref, its one entry, a `fixup` line
//! (`"early": true`) and one `owed` line, so the session briefs its builder while the tests still run. Reading stops there; the gate
//! runs to its end, and the batch's next attempt waits for both - the runner is in this attempt until its last unit, and the fix-up's
//! commit is taken only at a later step (`fixup::poll`).
//!
//! AT THE ATTEMPT'S END the fix-up already owed answers the attempt whatever else it shows (`fixup::owed`, `read_refusal`): the
//! batch waits for that one commit, and the red its gate shows again is read by today's rules (one fix-up a batch). WHY not eject a
//! red of another kind first, as a batch red in both kinds does when read at its end: the builder is already at work on the batch as
//! carried, and an ejection now would leave its commit on a base that is gone; its next attempt reads that red at one more gate.
//! Label: the algorithmically easier route.
//!
//! IN THE LANE'S OWN MODE (468 T25, lane-71's review finding f110): a snapshot batch at `review-tier` `develop-to-main` gates first
//! BESIDE its owed tier review (`snapshot::review::beside_if`) and, where no such gate stands, ALONE at the reply (`review::gated`),
//! both by `make done` - each now spawned and read here as `make land` is. The gate alone of a red review owes the fix-up with the
//! review's units beside its first red ([`Watch::also`]), as its attempt's end would. A fix-up owed beside the review takes its
//! commit only once the review's reply is recorded (`review::waits`), so the next attempt reads both. Each early `fixup` line names
//! its attempt's file, which is how its end finds it (`fixup::early_at`): the beside gate's attempt number is the next attempt's.
//!
//! THE LATER REDS OF THE SAME ATTEMPT (468 T20; lane-71's review finding f111; 461 FR-004, the GM 2026-11-28: "let's fix all the
//! coverage issues all at once"): once the fix-up is owed the reading goes on, every [`EVERY_S`] and once more at the gate's end
//! ([`later`]), and each red one pass fixes that its repair lacks - another crate's lint, the cover step's files, which always come
//! after lint - is appended to that ONE repair entry (`repairs::amend`, in place) with one `owed` wake naming the reds added
//! (`fixup::append`), so the builder already at work mends them in the same pass. Before it they reached only the attempt's
//! `ended` fixup line, which no brief reads, and the next attempt read them with the fix-up spent: placed ejects, unplaced halves.
//! A red tier review's reply recorded after a fix-up owed beside it joins the same repair at the runner's next poll (468 T30,
//! `fixup::reply_after`).

use std::path::Path;
use std::process::{Child, ExitStatus};
use std::time::{Duration, Instant, SystemTime};

use l7r_shared::guards::event_log_hooks::{log_path_in, now_stamp};

use super::{change_of, fixup, HandIn, Lane};
use crate::attribute::{self, Change, Red, Verdict};
use crate::log;

/// The environment's knob: the seconds between two readings of a running gate.
pub const KNOB: &str = "L7R_LANE_STREAM_S";
/// Its default (a GUESS knob: lint and format answer in seconds, and a reading costs one read of the attempt and of the feature's
/// event log).
pub const EVERY_S: f64 = 5.0;
/// A later reading's words for a red read while the gate runs.
const RUNNING: &str = "its gate still running";
/// How often the running `make` is asked whether it ended (the attempt's end is read at most this late).
const TICK: Duration = Duration::from_millis(100);

/// The attempt being watched: batch `id`'s attempt `n` of `todo` in `tree`, its output `attempt`, begun at `t0` (the event log's
/// stamp), its Phase lines filed under `spec`; `mixed` a set of several features; `also` the units a fix-up owed now answers beside
/// the gate's reds (a red tier review's, 468 T25).
pub(super) struct Watch<'a> {
    pub id: &'a str,
    pub tree: &'a Path,
    pub todo: &'a [&'a HandIn],
    pub n: usize,
    pub halving: bool,
    pub attempt: &'a Path,
    pub t0: &'a str,
    pub spec: &'a str,
    pub mixed: bool,
    pub also: &'a [String],
}

/// The seconds between readings: the knob's where it reads as a number of seconds, else [`EVERY_S`].
fn every(l: &Lane) -> f64 {
    let knob = (l.env)(KNOB).and_then(|v| v.trim().parse::<f64>().ok());
    knob.filter(|v| v.is_finite() && *v >= 0.0)
        .unwrap_or(EVERY_S)
}

/// Where a reading of the running attempt stands.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Reading {
    /// No fix-up owed yet: each reading asks [`early`].
    Watching,
    /// This attempt's fix-up owed: each reading, and one more at the gate's end, appends its later reds ([`later`], 468 T20).
    Appending,
    /// Nothing more to read: a halving, a fix-up spent before this attempt, or a line the lane could not write.
    Done,
}

/// `child` (the attempt's `make land`) waited for, the attempt read as it runs (the module's doc): its exit status.
///
/// # Errors
///
/// The wait's own.
pub(super) fn wait(l: &Lane, w: &Watch, mut child: Child) -> std::io::Result<ExitStatus> {
    let every = every(l);
    let mut at = if w.halving || fixup::Fix::read(l, w.id).spent {
        Reading::Done
    } else {
        Reading::Watching
    };
    let mut last = Instant::now();
    loop {
        if let Some(status) = child.try_wait()? {
            // the reds written between the last reading and the gate's end (468 T20)
            if at == Reading::Appending {
                let _ = later(l, w, "read at its gate's end");
            }
            return Ok(status);
        }
        std::thread::sleep(TICK);
        if at == Reading::Done || last.elapsed().as_secs_f64() < every {
            continue;
        }
        last = Instant::now();
        // a line the lane could not write stops the reading, never the gate: the attempt's end asks as before
        at = match at {
            Reading::Watching => match early(l, w) {
                Ok(true) => Reading::Appending,
                Ok(false) => Reading::Watching,
                Err(_) => Reading::Done,
            },
            _ => later(l, w, RUNNING).map_or(Reading::Done, |()| Reading::Appending),
        };
    }
}

/// Whether `r` is a red the fix-up is owed for while the gate runs (the module's doc), read against `changes`.
fn owes(r: &Red, changes: &[Change]) -> bool {
    r.one_pass()
        && !r.is_row()
        && !r.rides()
        && attribute::attribute(std::slice::from_ref(r), changes) != Verdict::Unplaced
}

/// EACH `make static` STEP ITS OWN UNIT (468 T29; the GM 2026-12-01: "is it better than having them report in parallel?"): the text
/// of every red static step so far ([`attribute::static_reds`], one line a step as it ends, `scripts/gates/static-run.sh`) - its kept
/// log under the common git directory `common`, or where that cannot be read its first findings - read beside the attempt's output.
/// At rust-only make done keeps static's output until the tests end, so a cover red's files reached the attempt's file only then
/// (lane-71.beside-2.log: `== static ==` after `hooks-test` and `counters-inert`); a crate's lint and format lines were the event
/// log's already as each crate ended.
pub(super) fn steps(
    common: &Path,
    events: &[serde_json::Value],
    span: (&str, &str),
    tree: &Path,
) -> String {
    let mut text = String::new();
    for (log, findings) in attribute::static_reds(events, span, tree) {
        let kept = (!log.is_empty())
            .then(|| std::fs::read_to_string(common.join(&log)).ok())
            .flatten();
        text.push('\n');
        text.push_str(&kept.unwrap_or_else(|| findings.join("\n")));
    }
    text
}

/// The attempt's reds so far, and the changes of its set.
fn so_far(l: &Lane, w: &Watch) -> (Vec<Red>, Vec<Change>) {
    let output = std::fs::read_to_string(w.attempt).unwrap_or_default();
    let events = log::lines_of(&log_path_in(w.tree, w.spec, l.env));
    let now = now_stamp(SystemTime::now());
    let output = output + &steps(l.common, &events, (w.t0, &now), w.tree);
    let changes: Vec<Change> = w
        .todo
        .iter()
        .map(|h| change_of(w.tree, h, w.mixed))
        .collect();
    (
        attribute::reds(&events, (w.t0, &now), w.tree, &output),
        changes,
    )
}

/// One reading of the running attempt: true where it owed the fix-up.
fn early(l: &Lane, w: &Watch) -> Result<bool, String> {
    let (reds, changes) = so_far(l, w);
    let mut units: Vec<String> = reds
        .into_iter()
        .filter(|r| owes(r, &changes))
        .map(|r| r.unit)
        .collect();
    if units.is_empty() {
        return Ok(false);
    }
    units.extend(w.also.iter().cloned());
    let at = w.attempt.to_string_lossy();
    fixup::early(l, (w.id, w.tree), w.todo, w.n, &units, &at)?;
    Ok(true)
}

/// A LATER READING OF AN ATTEMPT WHOSE FIX-UP IS OWED (468 T20): every red one pass fixes that its repair lacks - placed or not, an
/// owed guard message too, since the fix-up answers each wherever the record places it (`fixup::owed`'s doc) - appended to it with
/// one wake (`fixup::append`). Never a first-pass row: its whole text, which its unit cuts, is the brief's only at the asking
/// (462 T627), and the attempt's end routes it to the fix-up already (`read_refusal`).
fn later(l: &Lane, w: &Watch, how: &str) -> Result<(), String> {
    let at = w.attempt.to_string_lossy();
    let Some(asked) = fixup::early_at(l.common, w.id, w.n, &at) else {
        return Ok(());
    };
    let (reds, _) = so_far(l, w);
    let units: Vec<String> = reds
        .into_iter()
        .filter(|r| r.one_pass() && !r.is_row())
        .map(|r| r.unit)
        .collect();
    if units.is_empty() {
        return Ok(());
    }
    fixup::append(l, w.id, &asked, &units, how).map(|_| ())
}
