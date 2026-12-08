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
//! (`"early": true`) and one `owed` line, so the session briefs its builder while the tests still run - at `lane-dispatch` `runner`
//! the runner starts it then where the gate is beside the owed review, whose end makes no head start (468 T206), and, since 468
//! T227, wherever the gate runs - once the lint head start made in a tree of its own leaves something red (468 T207,
//! `fixup::head::beside`); one that head start would take whole is held for the attempt's end (`dispatch::builder`, BEFORE THE
//! GATE ENDS). Reading stops there; the gate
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
//! MAIN READ BESIDE THE REVIEW (468 T166): a gate beside an owed review ([`Watch::beside`]) also reads `origin/main`, fetched, every
//! [`MAIN_S`] seconds (the environment's [`MAIN_KNOB`] over it); once main holds every change of the set ([`overtaken`]) the gate
//! and every process under it are stopped, and `beside_if` ends the batch as superseded (`fixup/stuck.rs`). WHY: the runner, inside
//! the gate, read nothing of main, so four gates ran 28.6 minutes in all after the direct route had taken their batches (468 T162).
//!
//! THE LATER REDS OF THE SAME ATTEMPT (468 T20; lane-71's review finding f111; 461 FR-004, the GM 2026-11-28: "let's fix all the
//! coverage issues all at once"): once the fix-up is owed the reading goes on, every [`EVERY_S`] and once more at the gate's end
//! ([`later`]), and each red one pass fixes that its repair lacks - another crate's lint, the cover step's files, which always come
//! after lint - is appended to that ONE repair entry (`repairs::amend`, in place) with one `owed` wake naming the reds added
//! (`fixup::append`), so the builder already at work mends them in the same pass. Before it they reached only the attempt's
//! `ended` fixup line, which no brief reads, and the next attempt read them with the fix-up spent: placed ejects, unplaced halves.
//! A red tier review's reply recorded after a fix-up owed beside it joins the same repair at the runner's next poll (468 T30,
//! `fixup::reply_after`).
//!
//! ONE WAKE FOR REDS THAT COME TOGETHER (468 T37): lane-72's lint (2026-12-01, 19:24-19:30Z) woke the coordinating session 16 times
//! after its early fix-up, one crate's red a reading (rust/gate/crates/arbiter, checks, ci, claims ... rust/guard), gaps of 5 to 70 s,
//! when one shared crate's error turned every crate built on it red. So a later reading amends the repair at once (a builder briefed
//! meanwhile reads the entry whole) but HOLDS the wake ([`Held`]): it is said once no red has been added for [`WAKE_S`] seconds (the
//! environment's [`WAKE_KNOB`] over it), or at the gate's end, naming every red held. Where every red crate of the repair builds on
//! one red crate, the wake names it as the likely root ([`root::of`]).

use std::path::Path;
use std::process::{Child, ExitStatus};
use std::time::{Duration, Instant, SystemTime};

use l7r_shared::guards::event_log_hooks::{log_path_in, now_stamp};
use serde_json::Value;

use super::{change_of, fixup, HandIn, Lane};

mod root;
use crate::attribute::{self, Change, Red, Verdict};
use crate::log;

/// The environment's knob: the seconds between two readings of a running gate.
pub const KNOB: &str = "L7R_LANE_STREAM_S";
/// Its default (a GUESS knob: lint and format answer in seconds, and a reading costs one read of the attempt and of the feature's
/// event log).
pub const EVERY_S: f64 = 5.0;
/// The environment's knob: the seconds a later red's wake is held for another red to join it (468 T37).
pub const WAKE_KNOB: &str = "L7R_APPEND_WAKE_S";
/// Its default (a GUESS knob, `docs/process/audits/lane-append-wake.md`): lane-72's 16 appended wakes came 5 to 70 s apart (median 12 s),
/// so 90 s held them as one; the cost is up to that long before a builder at work hears of the first red held.
pub const WAKE_S: f64 = 90.0;
/// The environment's knob: the seconds between two readings of `origin/main` while a gate runs beside an owed review (468 T166).
pub const MAIN_KNOB: &str = "L7R_LANE_MAIN_S";
/// Its default (a GUESS knob: a reading is one `git fetch` of main and one `git log` over the batch's changes, about a second; the
/// four beside gates main overtook ran on 2.3 to 11.2 minutes past its move, 468 T162's report, so 30 s keeps nearly all of that).
pub const MAIN_S: f64 = 30.0;
/// A later reading's words for a red read while the gate runs.
const RUNNING: &str = "its gate still running";
/// Its words for a red read at the gate's end.
const AT_END: &str = "read at its gate's end";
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
    /// The gate beside an owed tier review or fix-up check (`snapshot::review::beside_if`): `origin/main` read as it runs, and the
    /// gate stopped once main holds every change of `todo` (468 T166, [`overtaken`]).
    pub beside: bool,
}

/// The seconds the environment's `knob` reads as, else `default`: between readings ([`KNOB`], [`EVERY_S`]), or a wake held
/// ([`WAKE_KNOB`], [`WAKE_S`]).
fn seconds(l: &Lane, knob: &str, default: f64) -> f64 {
    let value = (l.env)(knob).and_then(|v| v.trim().parse::<f64>().ok());
    value
        .filter(|v| v.is_finite() && *v >= 0.0)
        .unwrap_or(default)
}

/// THE WAKE HELD (468 T37, the module's doc): the reds appended to repair `repair` since its last wake, `how` the last came, and
/// when the last was added.
#[derive(Default)]
struct Held {
    repair: String,
    units: Vec<String>,
    how: &'static str,
    last: Option<Instant>,
}

impl Held {
    /// `added` to repair `r`, read `how`, held from now.
    fn add(&mut self, (r, added): (String, Vec<String>), how: &'static str) {
        if added.is_empty() {
            return;
        }
        self.repair = r;
        self.units.extend(added);
        self.how = how;
        self.last = Some(Instant::now());
    }

    /// Whether no red has joined for `wait` seconds.
    fn quiet(&self, wait: f64) -> bool {
        self.last.is_some_and(|t| t.elapsed().as_secs_f64() >= wait)
    }

    /// The held wake said, as one `owed` line (`fixup::wake`), with the likely root of the entry's red crates in `tree`; nothing
    /// where nothing is held. Emptied either way.
    fn say(&mut self, l: &Lane, w: &Watch) -> Result<(), String> {
        let held = std::mem::take(self);
        if held.units.is_empty() {
            return Ok(());
        }
        let entry = fixup::entry_of(l, &held.repair);
        let units: Vec<String> = entry["units"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
            .map(str::to_owned)
            .collect();
        let root = root::of(w.tree, &units);
        fixup::wake(
            l,
            w.id,
            &held.repair,
            (&held.units, held.how),
            root.as_deref(),
        )
    }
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
    let every = seconds(l, KNOB, EVERY_S);
    let hold = seconds(l, WAKE_KNOB, WAKE_S);
    let mut at = if w.halving || fixup::Fix::read(l, w.id).spent {
        Reading::Done
    } else {
        Reading::Watching
    };
    let mut pending = Held::default();
    let mut last = Instant::now();
    // a gate beside the review read against `origin/main` (468 T166): none other is
    let main_every = if w.beside {
        seconds(l, MAIN_KNOB, MAIN_S)
    } else {
        f64::INFINITY
    };
    let mut main_last = Instant::now();
    loop {
        if let Some(status) = child.try_wait()? {
            // the reds written between the last reading and the gate's end (468 T20), said with any held (468 T37)
            if at == Reading::Appending {
                if let Ok(added) = later(l, w) {
                    pending.add(added, AT_END);
                }
            }
            let _ = pending.say(l, w);
            return Ok(status);
        }
        std::thread::sleep(TICK);
        // main took every change while the gate beside the review ran: the gate stopped, its batch's end the caller's (468 T166)
        if main_last.elapsed().as_secs_f64() >= main_every {
            main_last = Instant::now();
            if overtaken(l, w.todo, Some(w.tree)) {
                stop(child.id());
                let status = child.wait()?;
                let _ = pending.say(l, w);
                return Ok(status);
            }
        }
        // the held wake said once no red has joined it for `hold` seconds (468 T37)
        if pending.quiet(hold) {
            at = pending.say(l, w).map_or(Reading::Done, |()| at);
        }
        if at == Reading::Done || last.elapsed().as_secs_f64() < every {
            continue;
        }
        last = Instant::now();
        // a line the lane could not write stops the reading, never the gate: the attempt's end asks as before
        at = match at {
            Reading::Watching => early(l, w).map_or(Reading::Done, |owed| {
                if owed {
                    Reading::Appending
                } else {
                    Reading::Watching
                }
            }),
            _ => later(l, w).map_or(Reading::Done, |added| {
                pending.add(added, RUNNING);
                Reading::Appending
            }),
        };
    }
}

/// MAIN OVERTOOK THE GATE (468 T166; 468 T162's report: lane-72, -73, -100 and -103's gates beside their reviews ran on 2.3 to 11.2
/// minutes, 28.6 in all, after `origin/main` took their every change by the direct route, since nothing read main while they ran):
/// whether `origin/main` holds every change of `todo` by the lane's one rule of carried (`builder_done::held_by`, as a batch awaiting
/// its fix-up is read superseded, `fixup/stuck.rs`) - fetched first in `fetch` where one is given, since the runner, inside the gate,
/// fetches nothing else meanwhile. None of an empty set.
pub(super) fn overtaken(l: &Lane, todo: &[&HandIn], fetch: Option<&Path>) -> bool {
    if let Some(tree) = fetch {
        let _ = super::git(tree, &["fetch", "-q", "origin", "main"]);
    }
    let commits: Vec<String> = todo.iter().map(|h| h.commit.clone()).collect();
    let held = l7r_gate_task::builder_done::held_by(&l.coordinator_tree(), "origin/main", &commits);
    !commits.is_empty() && commits.iter().all(|c| held.contains(c))
}

/// The gate `pid` stopped: it and every process under it sent TERM (`dispatch::builder::descendants`), never its process group,
/// which is the runner's own.
fn stop(pid: u32) {
    use crate::dispatch::builder::{descendants, signal, Target, SIGTERM};
    let below = descendants(Path::new("/proc"), pid);
    let pids: Vec<Target> = std::iter::once(pid)
        .chain(below)
        .map(Target::Process)
        .collect();
    // by kill(2), no `kill` program to fail at the process limit (468 T188), never to pid 0 or 1 (468 T190)
    signal(&pids, SIGTERM);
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
    // the reds so far as the head start reads them, for a gate beside the review (468 T207, `fixup::early`) and, where the runner
    // starts the builder, for every gate (468 T227: its builder started at this early red, the head start made beside it)
    let lint = fixup::head::of(&reds);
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
    let side = w.beside || l7r_shared::tiers::runner_dispatches(l.common);
    fixup::early(
        l,
        (w.id, w.tree),
        w.todo,
        w.n,
        &units,
        (&at, w.t0, side.then_some(&lint)),
    )?;
    Ok(true)
}

/// A LATER READING OF AN ATTEMPT WHOSE FIX-UP IS OWED (468 T20): every red one pass fixes that its repair lacks - placed or not, an
/// owed guard message too, since the fix-up answers each wherever the record places it (`fixup::owed`'s doc) - amended into it
/// (`fixup::amend`): the repair's id and the units added, whose wake [`Held`] says (468 T37). Never a first-pass row: its whole
/// text, which its unit cuts, is the brief's only at the asking (462 T627), and the attempt's end routes it to the fix-up already
/// (`read_refusal`).
fn later(l: &Lane, w: &Watch) -> Result<(String, Vec<String>), String> {
    let at = w.attempt.to_string_lossy();
    let (reds, _) = so_far(l, w);
    let units: Vec<String> = reds
        .into_iter()
        .filter(|r| r.one_pass() && !r.is_row())
        .map(|r| r.unit)
        .collect();
    // asked only while this attempt's fix-up is owed, an early one (`early` wrote it) and with a red to add
    let asked = fixup::early_at(l.common, w.id, w.n, &at).filter(|_| !units.is_empty());
    asked.map_or(Ok((String::new(), Vec::new())), |asked| {
        let r = asked["repair"].as_str().unwrap_or_default().to_owned();
        fixup::amend(l, &asked, &units).map(|added| (r, added))
    })
}
