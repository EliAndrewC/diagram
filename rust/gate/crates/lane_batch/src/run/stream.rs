// THE GATE READ AS IT RUNS (feature 468 T18; the GM 2026-12-01: "we have to wait for everything to be finished before beginning
// work fixing lint errors"). Before it the lane read an attempt only once `make land` ended - attempt 1's gate a median 222 s, at
// most 435 s (2026-12-01) - so a batch's fix-up builder started after the slowest phase although lint and format answer in seconds.
//
// WHILE `make land` RUNS ([`wait`]) the lane reads the attempt every [`EVERY_S`] seconds (the environment's [`KNOB`] over it): the
// attempt's output so far and the red Phase lines the gate's units have written to the event log since the attempt began - the
// very record [`crate::attribute::reds`] reads at its end, each unit's line written as it finishes. At the FIRST red that one pass
// fixes ([`step::owing`]: a crate's red `lint` or `format` line, or a file the cover step lists - never a first-pass row or an owed guard
// message, which the attempt's end routes by rules of their own), placed on a change of the set, no halving under way and the
// batch's one fix-up not yet asked, the fix-up is owed AT ONCE ([`super::fixup::early`]): its ref, its one entry, a `fixup` line
// (`"early": true`) and one `owed` line, so the session briefs its builder while the tests still run - at `lane-dispatch` `runner`
// the runner starts it then where the gate is beside the owed review, whose end makes no head start (468 T206), and, since 468
// T227, wherever the gate runs - once the lint head start made in a tree of its own leaves something red (468 T207,
// `fixup::head::beside`); one that head start would take whole is held for the attempt's end (`dispatch::builder`, BEFORE THE
// GATE ENDS). Reading stops there; the gate
// runs to its end, and the batch's next attempt waits for both - the runner is in this attempt until its last unit, and the fix-up's
// commit is taken only at a later step (`fixup::poll`).
//
// AT THE ATTEMPT'S END the fix-up already owed answers the attempt whatever else it shows (`fixup::owed`, `read_refusal`): the
// batch waits for that one commit, and the red its gate shows again is read by today's rules (one fix-up a batch). WHY not eject a
// red of another kind first, as a batch red in both kinds does when read at its end: the builder is already at work on the batch as
// carried, and an ejection now would leave its commit on a base that is gone; its next attempt reads that red at one more gate.
// Label: the algorithmically easier route.
//
// IN THE LANE'S OWN MODE (468 T25, lane-71's review finding f110): a snapshot batch at `review-tier` `develop-to-main` gates first
// BESIDE its owed tier review (`snapshot::review::beside_gate`) and, where no such gate stands, ALONE at the reply (`review::gated`),
// both by `make done` - each now spawned and read here as `make land` is. The gate alone of a red review owes the fix-up with the
// review's units beside its first red ([`Watch::also`]), as its attempt's end would. A fix-up owed beside the review takes its
// commit only once the review's reply is recorded (`review::waits`), so the next attempt reads both. Each early `fixup` line names
// its attempt's file, which is how its end finds it (`fixup::early_at`): the beside gate's attempt number is the next attempt's.
//
// MAIN READ BESIDE THE REVIEW (468 T166): a gate beside an owed review ([`Watch::beside`]) also reads `origin/main`, fetched, every
// [`MAIN_S`] seconds (the environment's [`MAIN_KNOB`] over it); once main holds every change of the set ([`overtaken`]) the gate
// and every process under it are stopped, and `beside_gate` ends the batch as superseded (`fixup/stuck.rs`). WHY: the runner, inside
// the gate, read nothing of main, so four gates ran 28.6 minutes in all after the direct route had taken their batches (468 T162).
//
// THE LATER REDS OF THE SAME ATTEMPT (468 T20; lane-71's review finding f111; 461 FR-004, the GM 2026-11-28: "let's fix all the
// coverage issues all at once"): once the fix-up is owed the reading goes on, every [`EVERY_S`] and once more at the gate's end
// ([`later`]), and each red one pass fixes that its repair lacks - another crate's lint, the cover step's files, which always come
// after lint - is appended to that ONE repair entry (`repairs::amend`, in place) with one `owed` wake naming the reds added
// (`fixup::append`), so the builder already at work mends them in the same pass. Before it they reached only the attempt's
// `ended` fixup line, which no brief reads, and the next attempt read them with the fix-up spent: placed ejects, unplaced halves.
// A red tier review's reply recorded after a fix-up owed beside it joins the same repair at the runner's next poll (468 T30,
// `fixup::reply_after`).
//
// ONE WAKE FOR REDS THAT COME TOGETHER (468 T37): lane-72's lint (2026-12-01, 19:24-19:30Z) woke the coordinating session 16 times
// after its early fix-up, one crate's red a reading (rust/gate/crates/arbiter, checks, ci, claims ... rust/guard), gaps of 5 to 70 s,
// when one shared crate's error turned every crate built on it red. So a later reading amends the repair at once (a builder briefed
// meanwhile reads the entry whole) but HOLDS the wake ([`Held`]): it is said once no red has been added for [`WAKE_S`] seconds (the
// environment's [`WAKE_KNOB`] over it), or at the gate's end, naming every red held. Where every red crate of the repair builds on
// one red crate, the wake names it as the likely root ([`root::of`]).

use std::fmt::Write as _;
use std::path::Path;
use std::process::{Child, ExitStatus};
use std::time::{Duration, Instant, SystemTime};

use super::seam::drive;
use super::{change_of, fixup, HandIn, Lane};
use l7r_base::layout::log_path_in;
use l7r_event_log::guards::event_log_hooks::now_stamp;

mod root;
mod step;
use crate::attribute::{self, Change, Red};
use crate::log;
use crate::place::Place;
use step::{Desc, Do, Held, Outcome, What};

// The environment's knob: the seconds between two readings of a running gate.
pub const KNOB: &str = "L7R_LANE_STREAM_S";
// Its default (a GUESS knob: lint and format answer in seconds, and a reading costs one read of the attempt and of the feature's
// event log).
pub const EVERY_S: f64 = 5.0;
// The environment's knob: the seconds a later red's wake is held for another red to join it (468 T37).
pub const WAKE_KNOB: &str = "L7R_APPEND_WAKE_S";
// Its default (a GUESS knob, `docs/process/audits/lane-append-wake.md`): lane-72's 16 appended wakes came 5 to 70 s apart (median 12 s),
// so 90 s held them as one; the cost is up to that long before a builder at work hears of the first red held.
pub const WAKE_S: f64 = 90.0;
// The environment's knob: the seconds between two readings of `origin/main` while a gate runs beside an owed review (468 T166).
pub const MAIN_KNOB: &str = "L7R_LANE_MAIN_S";
// Its default (a GUESS knob: a reading is one `git fetch` of main and one `git log` over the batch's changes, about a second; the
// four beside gates main overtook ran on 2.3 to 11.2 minutes past its move, 468 T162's report, so 30 s keeps nearly all of that).
pub const MAIN_S: f64 = 30.0;
// How often the running `make` is asked whether it ended (the attempt's end is read at most this late).
const TICK: Duration = Duration::from_millis(100);

// The attempt being watched: batch `id`'s attempt `n` of `todo` in `tree`, its output `attempt`, begun at `t0` (the event log's
// stamp), its Phase lines filed under `spec`; `mixed` a set of several features; `also` the units a fix-up owed now answers beside
// the gate's reds (a red tier review's, 468 T25).
pub struct Watch<'a> {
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
    // The gate beside an owed tier review or fix-up check (`snapshot::review::beside_gate`): `origin/main` read as it runs, and the
    // gate stopped once main holds every change of `todo` (468 T166, [`overtaken`]).
    pub beside: bool,
}

// The seconds the environment's `knob` reads as, else `default`: between readings ([`KNOB`], [`EVERY_S`]), or a wake held
// ([`WAKE_KNOB`], [`WAKE_S`]).
fn seconds(l: &Lane, knob: &str, default: f64) -> f64 {
    let value = (l.env)(knob).and_then(|v| v.trim().parse::<f64>().ok());
    value
        .filter(|v| v.is_finite() && *v >= 0.0)
        .unwrap_or(default)
}

// `child` (the attempt's `make land`) waited for, the attempt read as it runs (the module's doc): its exit status. The order is
// the decider's ([`step::next`], 491 T07), the calls [`act`]'s.
//
// # Errors
//
// The wait's own.
pub fn wait(l: &Lane, w: &Watch, mut child: Child) -> std::io::Result<ExitStatus> {
    let began = Instant::now();
    drive(&described(l, w), step::next, |a| {
        let what = act(l, w, (&mut child, began), a)?;
        let at = began.elapsed().as_secs_f64();
        Ok(Outcome { at, what })
    })
    .map_err(std::io::Error::other)?;
    // reaped already: its status again
    child.wait()
}

// THE READER: what the decider reads before the gate is waited on ([`Desc`]). Only a gate beside the review is read against
// `origin/main` (468 T166).
fn described(l: &Lane, w: &Watch) -> Desc {
    let main = w.beside.then(|| seconds(l, MAIN_KNOB, MAIN_S));
    Desc {
        every: seconds(l, KNOB, EVERY_S),
        hold: seconds(l, WAKE_KNOB, WAKE_S),
        main: main.unwrap_or(f64::INFINITY),
        reads: !w.halving && !fixup::Fix::read(l, w.id).spent,
    }
}

// THE ACTOR: one call of `a` over the gate `child`, the clock at 0 at `began`; a line that could not be written is an outcome, the
// decider's to read, and only the gate's own wait is an error.
fn act(l: &Lane, w: &Watch, (child, began): (&mut Child, Instant), a: Do) -> Result<What, String> {
    Ok(match a {
        Do::Watch(until) => watched(child, began, until)?,
        Do::Main => What::Main(overtaken(l, w.todo, Some(w.tree))),
        // main took every change while the gate beside the review ran: its batch's end is the caller's (468 T166)
        Do::Stop => {
            stop(child.id());
            child.wait().map_err(words)?;
            What::Stopped
        }
        Do::Say(held) => What::Said(say(l, w, &held).is_ok()),
        Do::Early => early(l, w).map_or(What::Failed, What::Owed),
        Do::Later => later(l, w).map_or(What::Failed, |(r, added)| What::Added(r, added)),
    })
}

// The gate's own wait failing, in words.
#[expect(
    clippy::needless_pass_by_value,
    reason = "`map_err` hands the error over whole"
)]
fn words(e: std::io::Error) -> String {
    e.to_string()
}

// The gate `child` waited on until it ends or the clock begun at `began` reads `until`, asked every [`TICK`].
fn watched(child: &mut Child, began: Instant, until: f64) -> Result<What, String> {
    loop {
        if child.try_wait().map_err(words)?.is_some() {
            return Ok(What::Ended);
        }
        std::thread::sleep(TICK);
        if began.elapsed().as_secs_f64() >= until {
            return Ok(What::Due);
        }
    }
}

// The wake `held` said, as one `owed` line (`fixup::wake`), with the likely root of the entry's red crates in the watched tree.
fn say(l: &Lane, w: &Watch, held: &Held) -> Result<(), String> {
    let units = fixup::units_of(&fixup::entry_of(l, &held.repair));
    let root = root::of(w.tree, &units);
    fixup::wake(
        l,
        w.id,
        &held.repair,
        (&held.units, held.how),
        root.as_deref(),
    )
}

// MAIN OVERTOOK THE GATE (468 T166; 468 T162's report: lane-72, -73, -100 and -103's gates beside their reviews ran on 2.3 to 11.2
// minutes, 28.6 in all, after `origin/main` took their every change by the direct route, since nothing read main while they ran):
// whether `origin/main` holds every change of `todo` by the lane's one rule of carried (`builder_done::held_by`, as a batch awaiting
// its fix-up is read superseded, `fixup/stuck.rs`) - fetched first in `fetch` where one is given, since the runner, inside the gate,
// fetches nothing else meanwhile. None of an empty set.
#[must_use]
pub fn overtaken(l: &Lane, todo: &[&HandIn], fetch: Option<&Path>) -> bool {
    if let Some(tree) = fetch {
        let _ = super::git(tree, &["fetch", "-q", "origin", "main"]);
    }
    let commits: Vec<String> = todo.iter().map(|h| h.commit.clone()).collect();
    let held = l7r_gate_task_base::held::held_by(&l.coordinator_tree(), "origin/main", &commits);
    step::takes_all(&commits, &held)
}

// The gate `pid` stopped: it and every process under it sent TERM (`dispatch::builder::descendants`), never its process group,
// which is the runner's own.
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

// EACH `make static` STEP ITS OWN UNIT (468 T29; the GM 2026-12-01: "is it better than having them report in parallel?"): the text
// of every red static step so far ([`attribute::static_reds`], one line a step as it ends, `scripts/gates/static-run.sh`) - its kept
// log under the common git directory `common`, or where that cannot be read its first findings - read beside the attempt's output.
// At rust-only make done keeps static's output until the tests end, so a cover red's files reached the attempt's file only then
// (lane-71.beside-2.log: `== static ==` after `hooks-test` and `counters-inert`); a crate's lint and format lines were the event
// log's already as each crate ended.
#[must_use]
pub fn steps(
    common: &Path,
    events: &[serde_json::Value],
    span: (&str, &str),
    place: &Place,
) -> String {
    let mut text = String::new();
    for (log, findings) in attribute::static_reds(events, span, place) {
        let kept = (!log.is_empty())
            .then(|| std::fs::read_to_string(common.join(&log)).ok())
            .flatten();
        text.push('\n');
        text.push_str(&kept.unwrap_or_else(|| findings.join("\n")));
    }
    text
}

// THE RED HOOK SUITES OF ATTEMPT `n` OF BATCH `id` SINCE `t0` (501 T77), as `make hooks-test` would name them at its end, a line each:
// read from the file each red suite adds itself to as it ends (`tests/hooks/hookrun.sh`'s `red_at_attempt`), so a run killed
// before its summary still names them. A gate beside the review shares its number with the next attempt, so a suite whose kept log
// was stamped before `t0` is the other gate's.
pub fn hook_reds(common: &Path, (id, n): (&str, usize), t0: &str) -> String {
    let file = common.join("hooks-test/reds").join(format!("{id}-{n}"));
    let since: String = t0.chars().filter(|c| !matches!(c, '-' | ':')).collect();
    let since = since.trim_end_matches('Z');
    let mut text = String::new();
    for line in std::fs::read_to_string(file).unwrap_or_default().lines() {
        let Some((job, log)) = line.split_once(' ') else {
            continue;
        };
        let stamp = log.rsplit('/').next().unwrap_or_default();
        if stamp >= since {
            let log = common.join(log);
            let _ = write!(
                text,
                "\nHOOK TESTS FAILED: {job} (whole log kept: {})\n",
                log.display()
            );
        }
    }
    text
}

// The attempt's reds so far, the changes of its set, and the text they were read from.
fn so_far(l: &Lane, w: &Watch) -> (Vec<Red>, Vec<Change>, String) {
    let output = std::fs::read_to_string(w.attempt).unwrap_or_default();
    let events = log::lines_of(&log_path_in(w.tree, w.spec, l.env));
    let now = now_stamp(SystemTime::now());
    let place = Place::read(w.tree, &events);
    let output = output
        + &steps(l.common, &events, (w.t0, &now), &place)
        + &hook_reds(l.common, (w.id, w.n), w.t0);
    let changes: Vec<Change> = w
        .todo
        .iter()
        .map(|h| change_of(w.tree, h, w.mixed))
        .collect();
    (
        attribute::reds(&events, (w.t0, &now), &place, &output),
        changes,
        output,
    )
}

// One reading of the running attempt: true where it owed the fix-up.
fn early(l: &Lane, w: &Watch) -> Result<bool, String> {
    let (reds, changes, _) = so_far(l, w);
    // the reds so far as the head start reads them, for a gate beside the review (468 T207, `fixup::early`) and, where the runner
    // starts the builder, for every gate (468 T227: its builder started at this early red, the head start made beside it)
    let lint = fixup::head::of(&reds);
    let units = step::owing(&reds, &changes, w.also);
    if units.is_empty() {
        return Ok(false);
    }
    let at = w.attempt.to_string_lossy();
    let side = w.beside || l7r_lane::tiers::runner_dispatches(l.common);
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

// A LATER READING OF AN ATTEMPT WHOSE FIX-UP IS OWED (468 T20): every red one pass fixes that its repair lacks - placed or not, an
// owed guard message too, since the fix-up answers each wherever the record places it (`fixup::owed`'s doc) - amended into it
// (`fixup::amend`): the repair's id and the units added ([`step::joining`]), whose wake [`Held`] says (468 T37).
fn later(l: &Lane, w: &Watch) -> Result<(String, Vec<String>), String> {
    let at = w.attempt.to_string_lossy();
    let (reds, _, output) = so_far(l, w);
    let units = step::joining(&reds, &output);
    // asked only while this attempt's fix-up is owed, an early one (`early` wrote it) and with a red to add
    let asked = fixup::early_at(l.common, w.id, w.n, &at).filter(|_| !units.is_empty());
    asked.map_or(Ok((String::new(), Vec::new())), |asked| {
        let r = asked["repair"].as_str().unwrap_or_default().to_owned();
        fixup::amend(l, &asked, &units).map(|added| (r, added))
    })
}

#[cfg(test)]
mod tests;
