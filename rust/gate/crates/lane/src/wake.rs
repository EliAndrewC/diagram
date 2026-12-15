//! THE COORDINATOR'S WAKE-UP (feature 461 T20, plan D9, FR-005): `l7r-gate lane wait` behind `make lane-wait`, which the
//! coordinator runs with `run_in_background: true` and so is woken when it exits. It blocks until the lane writes a line owed to the
//! coordinator past the read mark - a landed batch's one status line, a repair entry naming the fresh agent to dispatch, an arbiter
//! owed - prints those lines, moves the mark and exits 0. It has no ceiling of its own: it wakes the session only for what FR-005
//! lists. The mark is `l7r_shared::lane_wake`'s, which the prompt hook (`clone-sync-hooks`) reads too, so a wait killed early loses
//! nothing and a line the prompt showed is not shown again.
//!
//! THE RUNNER DEAD has no writer of its own: a killed runner writes nothing, and a runner that stopped on an error (a stopped carry, a
//! refused landing) writes its `stop` line but owes nothing, so a wait reading only `owed` lines would block for ever over a stranded
//! batch. So the wait writes that line itself ([`dead`]): no runner holds the lock, the log's last batch is open, and no `owed` line
//! naming it (such a line, or the runner's own red line) was written since the runner's last `start` - said once a death, so a re-armed wait blocks until the next start's lines - and held for
//! [`DEAD_GRACE_S`] first, so a runner a hand-in is still starting is not called dead. Its `owed` line carries `"why": "runner"`, the
//! key of "said once". In PHASE 1 a lane with no open batch is quiet whatever the runner does: an `idle` or `make lane-stop` end, and
//! waiting hand-ins with no runner (the coordinator lands them by hand), wake no one. Label: the easier route (D9's "the runner dead",
//! read as a stranded batch, the one case in which no other line will come).
//!
//! FROM PHASE 2'S BASE (`l7r_shared::lane_wake::serves_hand_ins`, 461 T56, T130: `origin` and `staged`) every hand-in starts the runner, so a WAITING hand-in no runner
//! serves past the grace is a runner that died or never started (its start's `START_WAIT_S` passed, T51), and nothing else will
//! come - while the Stop rule keeps this wait armed over it (`lane_wake::holds`, 461 T64). So with no batch open the wait says it
//! once ([`unserved`]): one `owed` line, `"why": "runner"`, the hand-ins' commits under `unserved` (a key `log::mentions` does not
//! read, so the line moves no hand-in's state), said once a hand-in a start - a failed start writes no `start` line, so the key is
//! the commit, not the death, and a later hand-in whose start fails too is said itself. A hand-in older than a `make lane-stop` since
//! the last start is quiet: the coordinator stopped the runner over it on purpose (a decision, the easier route; one handed in after
//! the stop starts a runner, and its failure is said).
//!
//! A BATCH STALLED (461 T107): batch 461-4's gate ran 4 h 51 min (06:42Z to 11:33Z 2026-11-28), a test binary hung, the runner alive
//! and the log silent, and nothing above wakes for that, so the coordinator learned of it only when the GM asked. So with the runner
//! alive the wait reads the log each tick (about 56 KB that day, against a 5 s period) and, once the open batch has written no line
//! but an `owed` one for [`STALL_S`] - nor its runner started within it, a resume counting from its `start` line - writes one `owed` line itself ([`stalled`]): the batch, its silence, its state and its newest
//! attempt file, `"why": "stalled"` - said once a silence, so a re-armed wait is quiet until the batch writes again. It is a wake
//! FR-005 does not list: the GM's words of 2026-11-28 ("things look like they've been idle since 3am ... sounds like our tooling needs
//! a fix for that!") ask it. Label: the easier route - the wait, which the Stop rule keeps armed over an open batch, rather than the
//! stall watchdog, which reads a session's processes and not the lane's log.
//!
//! UNDER A HOLD (461 T152, `crate::hold`) no runner is no fault: with `l7r-lane/hold.json` standing the wait writes neither the
//! death line nor the unserved one - both would say `make lane-start`, which the hold refuses - and blocks on, its grace started
//! again at the release. A live runner's stalled batch is still said: a hold leaves the batch in flight to finish. A HOLD GONE STALE
//! WAKES IT ONCE ([`held_stale`], the plan review of T152): once the hold is `LANE_HOLD_STALE_S` old (`lane_hold::STALE_S`, the Stop
//! rule's bound) with a batch open or a hand-in waiting under it, the wait writes one `owed` line - the hold's age, holder and
//! reason, what waits, `make lane-release` - `"why": "hold"`, `held_since` the hold's time, the key of "said once a hold". WHY:
//! the Stop rule and the prompt's line reach the coordinator only when it takes a turn, and a hold forgotten right after a
//! landing by hand (younger than the bound at that turn's Stop) would otherwise leave the hand-ins waiting with nothing to wake
//! the session - the "idle since 3am" failure the stall line above was built for.
//!
//! THE HEARTBEAT (464 T160, T158's part 3; `l7r_shared::lane_wake::heartbeat`): every line above is a runner's or a stall the
//! wait can name from the lane's log, and lane-43 held the lane 12 h (12:26Z 2026-11-30 to 00:56Z 2026-12-01) with none of them
//! said. So, past them all, once `origin/main` has not moved for [`Wait::heartbeat_s`] while the lane has work (`develop` ahead of
//! it, a batch open, a hand-in waiting), the wait writes one `owed` line naming what the lane waits on, `"why": "heartbeat"`, keyed
//! by main's tip and the ceiling's count - said once a ceiling, so an hourly wake while the stall lasts, never one a poll. The
//! pool-idle Stop rule holds the session's Stop over the same stall where no wait runs.
//!
//! THE PROMOTION'S HEARTBEAT (477 T104, [`promotion`]): after the heartbeat, the same way, the correctness tier that has taken no
//! snapshot for `LANE_TIER_FROZEN_S` while `staging` stands ahead of `develop` (once a ceiling), and an open repair no builder's
//! tree holds filed `LANE_REPAIR_UNHELD_S` ago (once a repair) - the 2026-12-07 freeze after check-1636 and r329.
//!
//! WAKES THAT OWE NOTHING (468 T129; the GM 2026-12-03: "That is sooooooo much output and so many turns!" - five wakes in 14
//! minutes after the morning report, each a landed batch or a fast-forward): an `owed` line written `info`
//! (`l7r_shared::lane_wake::INFO` - a batch landed in the landed line's own form, main fast-forwarded by filings, develop's own
//! commits landed, a heartbeat while the lane's log still moves, [`moving`]) ends no wait. It stays past the mark and is printed,
//! summed up in ONE line, ahead of the next line that owes an action (`lane_wake::wake_lines`).
//!
//! WAKES FROM OUTSIDE THE LOG (470 T114, [`outside`]): an owed item come due since the wait started, and a handout refusal the wait
//! saw standing (470 T108) that stands no more while the pool is idle, and (468 T184, [`offer`]) a pick `make builder-next` newly
//! offers with no builder in flight - each said once as the wait's own line, the lines owing
//! nothing that lie past the mark summed up before it. The tooling run of 2026-12-04 stalled 11 hours with neither said.
//! And (468 T275, [`drained`]) the lane gone IDLE - nothing held, open, waiting, ahead of `origin/main` or offered - over a main it
//! was not idle over as the wait started: once a drain, so each batch landed that leaves the lane empty wakes it once.
//!
//! THE QUIET WAIT (477 T446, RN-191, [`quiet`]): at `run-dispatch=runner` with a run list standing, an `owed` line naming the
//! repair a builder takes (a fix-up started or appended to, the correctness tier's repair) is held, and a stall line (heartbeat,
//! frozen tier) is held while a runner, a run-list builder or a repair builder the runner started works the lane (477 T486) - each printed
//! ahead of the next line that wakes, every other line waking as ever (the run list landed among them); a pick offered, a
//! handout served again and the lane drained wake nothing.
//!
//! Its command line is exactly `<dir>/l7r-gate lane wait`, no flag (its knobs from the environment), because the stall watchdog's
//! `waits_on_lane` (`stall_watchdog_hooks/pass.rs`, 461 T12) matches that argv.

use std::collections::BTreeSet;
use std::fmt::Write as _;
use std::path::Path;
use std::time::{Duration, SystemTime};

use l7r_gate_core::Reply;
use l7r_shared::base_refused::{self, Refused};
use l7r_shared::lane_hold::Hold;
use l7r_shared::lane_wake::{heartbeat, owes, take_unread_split, wake_lines, INFO};
use l7r_shared::owed_due;
use serde_json::json;

use crate::log::{self, Batch, HandIn};
use crate::runner;

pub mod drained;
pub mod offer;
mod pair;
pub mod promotion;
pub mod quiet;

/// GUESS knob (`LANE_WAIT_POLL_S`): the wait's period. A line waits at most this long to wake the coordinator, against a gate of
/// minutes; each tick probes the runner's lock and reads the log (461 T107, T120).
pub const WAIT_POLL_S: f64 = 5.0;
/// GUESS knob (`LANE_DEAD_GRACE_S`): how long no runner must hold the lock over an open batch before the wait calls it dead - past a
/// start's `START_WAIT_S` (5 s) and a short rebuild of the lane tree's `l7r-gate` (461 T51), short against a gate's minutes.
pub const DEAD_GRACE_S: f64 = 30.0;
/// GUESS knob (`LANE_STALL_S`, 461 T107): how long a live runner's open batch may write no line before the wait says it stalled. WHY
/// 45 minutes: the lane's honest attempts ran 0.3 to 28.5 minutes (15 `run` lines of `l7r-lane/lane.jsonl`, 2026-11-28T02Z to 11Z,
/// read 2026-11-28; the 16th was batch 461-4's 290.5-minute hang), so 45 is 1.6 times the slowest; a test hung past the checks'
/// ceiling (`L7R_RUST_CEILING_MS`, 15 minutes) is ended before it, and this says what the ceiling does not end - a build, a claims
/// round, a push.
pub const STALL_S: f64 = 45.0 * 60.0;
/// GUESS knob (`LANE_FIXUP_STALL_S`, 461 T120): how long an open batch may await its fix-up builder's commit before the wait says
/// so, once. A batch in that state is WAITING, not stalled: [`STALL_S`] never fires on it, nor a death line, its runner alive or
/// ended (it ends idle while the builder works). WHY a bound at all, and not none: the fix-up's one wake may be the last line the
/// lane writes until a commit arrives, so a builder never briefed, or one that died, would leave the batch open - and every later
/// hand-in behind it (the freeze) - with nothing said. WHY three hours: nothing - no fix-up builder has run yet, so no time of one
/// is measured; a GUESS to be set from the first fix-up builders' own times (their `fixup` line to the next `carry`).
pub const FIXUP_STALL_S: f64 = 3.0 * 60.0 * 60.0;
/// GUESS knob (`LANE_APPEND_SETTLE_S`, 468 T45): how long an unread wake of reds appended to a fix-up (an `owed` line with
/// `appended`, `runner::run::fixup::wake`) is held for another to join it, counted from the oldest held ([`settling`]). WHY: after
/// 468 T37's hold in the stream, each attempt still woke the session twice at its gate's end - the reds read at the end, then the
/// tier review's reply at the runner's next poll - 7 to 23 s apart (lane-72 19:43:50/57Z, lane-73 21:40:10/29Z 2026-12-01;
/// lane-84 05:37:56Z/05:38:19Z, lane-85 06:31:53Z/06:32:00Z 2026-12-02; `.git/l7r-lane/lane.jsonl`), so 30 s takes each pair as one.
/// The cost: up to that long before the session hears of an appended red, whose repair entry is amended at once.
pub const SETTLE_S: f64 = 30.0;
/// The `why` of the `owed` line the wait writes for a dead runner, the key of "said once a death".
pub const DEAD: &str = "runner";
/// The `why` of the `owed` line the wait writes for a stalled batch (461 T107), the key of "said once a silence".
pub const STALLED: &str = "stalled";
/// The `why` of the `owed` line the wait writes for a hold gone stale over waiting work (461 T152), the key - with the line's
/// `held_since` - of "said once a hold".
pub const HOLD: &str = "hold";
/// The field of the runner's own `owed` line that says it stopped with its batch open (461 T15), so no death line follows it.
pub const STOPPED: &str = "stopped";

/// What one wait reads and calls, handed in so a test drives it on a clock of its own.
pub struct Wait<'a> {
    pub common: &'a Path,
    pub poll_s: f64,
    pub grace_s: f64,
    /// [`STALL_S`], or its knob.
    pub stall_s: f64,
    /// [`FIXUP_STALL_S`], or its knob.
    pub fixup_stall_s: f64,
    /// `lane_hold::STALE_S`, or its knob `LANE_HOLD_STALE_S`: the age at which a hold over waiting work wakes the wait.
    pub hold_s: f64,
    /// `l7r_shared::lane_wake::heartbeat::HEARTBEAT_S`, or its knob `LANE_HEARTBEAT_S` (464 T160): how long `origin/main` may stand
    /// unmoved while the lane has work before the wait says so - once a ceiling the stall lasts.
    pub heartbeat_s: f64,
    /// [`SETTLE_S`], or its knob `LANE_APPEND_SETTLE_S` (468 T45).
    pub settle_s: f64,
    /// Seconds since the epoch.
    pub now: &'a dyn Fn() -> f64,
    pub sleep: &'a dyn Fn(f64),
    /// Whether a runner holds the lane's lock.
    pub alive: &'a dyn Fn() -> bool,
    /// The hand-ins waiting ([`waiting_on`]), asked only from phase 2's base (461 T56): none in phase 1, whose hand-ins start no runner.
    pub waiting: Option<&'a dyn Fn() -> Vec<HandIn>>,
    /// Whether a builder could be handed work now - a pool tree free under the count and a pick (`l7r_shared::builder_queue::idle`,
    /// 470 T114) - asked only once a handout refusal this wait saw standing stands no more; none where the clone has no pool.
    pub pool_idle: Option<&'a dyn Fn() -> bool>,
    /// The pick and next picks `make builder-next` would offer with no builder in flight and how long a new one must stand before
    /// it wakes the wait (468 T184, T185, [`offer`]); none where the clone has no pool.
    pub offer: Option<offer::Offer<'a>>,
    /// The `origin/main` tip the lane is idle over, none where it is not ([`drained::idle`], 468 T275); none where the clone has no
    /// pool.
    pub drained: Option<&'a dyn Fn() -> Option<String>>,
    /// The correctness tier frozen and the repairs no builder holds (477 T104, [`promotion`]); none where the clone has no pool.
    pub promotion: Option<promotion::Watch<'a>>,
    /// The quiet wait's own asking (477 T446, [`quiet`]): some where the run list is the runner's ([`quiet::on`]), and then only
    /// what the session owes, the list's landing and a stall nothing alive works end the wait.
    pub quiet: Option<quiet::Quiet<'a>>,
}

/// The open batch a dead runner left, where the wait owes the coordinator that line (asked only once no runner holds the lock): the
/// log's last batch open, and no `owed` line since the last `start` that tells its death - a [`DEAD`] line, or the runner's own line
/// for that batch that it stopped with the batch open ([`STOPPED`]: today a `make land` with no exit code, `run.rs`), after which a
/// death line would wake the coordinator twice for one stop, a wake FR-005 does not list (461 T20's plan review). WHY that field and
/// not any line of the batch (T20's rule, written for T14's red stand-in, which stopped the runner): since T15 a red attempt's
/// ejection owes its line and the runner goes on to the next attempt, so a runner killed after it left an open batch no line said.
#[must_use]
pub fn dead(lane: &[serde_json::Value]) -> Option<Batch> {
    let since = lane
        .iter()
        .rposition(|l| l["event"] == "start")
        .map_or(0, |i| i + 1);
    // a batch awaiting its fix-up is left by a runner that ended idle, on purpose (461 T120): no death
    let open = log::batches(lane).pop().filter(Batch::open)?;
    let open = Some(open).filter(|b| b.state != log::BatchState::Fixing)?;
    // ... and one awaiting its tier review, the same (464 T09; read by its state since T19)
    let open = Some(open).filter(|b| b.state != log::BatchState::Reviewing)?;
    let told = lane[since..].iter().any(|l| {
        l["event"] == "owed"
            && (l["why"] == DEAD || (l["batch"] == open.id.as_str() && l[STOPPED] == true))
    });
    (!told).then_some(open)
}

/// The open batch of a live runner that has written no line for `bound` seconds at `now`, and its silence in seconds, where the wait
/// owes the coordinator that line (461 T107): silence counted from the batch's last line that is not an `owed` one, or from the
/// runner's last `start` where that is later, and said once - no [`STALLED`] line of the batch since. A line whose `utc` does not
/// parse, or a clock behind it, is quiet. WHY the `start`: a batch left open by a runner that stopped or died (a refusal before the
/// ticks after a green gate stops it so, 461 T109) is resumed by the next runner, which writes no line of the batch until its carries
/// end, so a batch that lay stopped past the bound read as stalled at the resume's first tick, and the line told the coordinator to
/// end a healthy run (found at T107's repair, 2026-11-28, read from `runner/run.rs`'s `resume`).
#[must_use]
pub fn stalled(lane: &[serde_json::Value], now: f64, bound: f64) -> Option<(Batch, f64)> {
    let at = |l: &serde_json::Value| l7r_shared::iso::parse(l["utc"].as_str()?);
    let open = log::batches(lane).pop().filter(Batch::open)?;
    // a batch awaiting its fix-up is waiting, not silent (461 T120): its own bound, [`awaiting`]
    let open = Some(open).filter(|b| b.state != log::BatchState::Fixing)?;
    let open = Some(open).filter(|b| b.state != log::BatchState::Reviewing)?;
    let last = open.lines.iter().rposition(|l| l["event"] != "owed")?;
    let started = lane.iter().rev().find(|l| l["event"] == "start");
    let from = at(&open.lines[last])?.max(started.and_then(at).unwrap_or(f64::MIN));
    let told = open.lines[last..]
        .iter()
        .any(|l| l["why"] == STALLED && !at(l).is_some_and(|t| t < from));
    (now - from >= bound && !told).then_some((open, now - from))
}

/// The open batch that has awaited its fix-up's commit for `bound` seconds at `now` (461 T120, [`FIXUP_STALL_S`]), with its wait in
/// seconds and its repair entry's id: counted from its `fixup` line, said once - no [`STALLED`] line of the batch after that line -
/// and asked whether or not a runner lives. A `fixup` line whose `utc` does not parse is quiet.
#[must_use]
pub fn awaiting(lane: &[serde_json::Value], now: f64, bound: f64) -> Option<(Batch, f64, String)> {
    let open = log::batches(lane).pop()?;
    let asked = open.lines.iter().rposition(|l| l["event"] == "fixup")?;
    let from = l7r_shared::iso::parse(open.lines[asked]["utc"].as_str()?)?;
    let told = open.lines[asked..].iter().any(|l| l["why"] == STALLED);
    let repair = open.lines[asked]["repair"].as_str().unwrap_or_default();
    (open.state == log::BatchState::Fixing && now - from >= bound && !told)
        .then(|| (open.clone(), now - from, repair.to_owned()))
}

/// The line a batch long awaiting its fix-up owes: the batch, its wait, its entry and its ref, and what to look for.
#[must_use]
pub fn awaiting_line(common: &Path, b: &Batch, waited: f64, repair: &str) -> String {
    // what the ref holds, read from it (461 T156: a ref moved to anything but the one commit the lane takes was "none yet")
    let asked = b.lines.iter().rev().find(|l| l["event"] == "fixup");
    let holds = runner::run::fixup_holds(common, asked.unwrap_or(&serde_json::Value::Null), &b.id);
    format!(
        "lane: batch {} has awaited its fix-up builder's commit for {:.0} minutes (repair {repair}, kind fixup): {holds} Nothing joins the batch, and no later hand-in lands, until that commit arrives",
        b.id,
        waited / 60.0,
    )
}

/// The line a stalled batch owes: the batch, its silence, its state and its newest attempt file under `common` (by name: an attempt's
/// is `<batch>-<n>.log`, a carry's `<batch>-carry-<sha>.log`), and what to do.
#[must_use]
pub fn stalled_line(common: &Path, b: &Batch, quiet: f64) -> String {
    let prefix = format!("{}-", b.id);
    let newest = std::fs::read_dir(common.join(log::DIR).join(runner::run::ATTEMPTS))
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| e.file_name().to_string_lossy().starts_with(&prefix))
        .filter_map(|e| Some((e.metadata().ok()?.modified().ok()?, e.path())))
        .max();
    let file = newest.map_or("none yet".to_owned(), |(_, p)| p.display().to_string());
    format!(
        "lane: batch {} has written no line for {:.0} minutes ({}) with the runner alive - its attempt file: {file}; read its tail \
         for the step that hangs, and make lane-stop NOW=1 ends the batch (resumed at the next make lane-start)",
        b.id,
        quiet / 60.0,
        b.state
    )
}

/// The line a dead runner's batch owes: the batch, its changes, the runner's last stop (none where it was killed) and the command.
#[must_use]
pub fn dead_line(lane: &[serde_json::Value], b: &Batch) -> String {
    let last = lane
        .iter()
        .rev()
        .find(|l| l["event"] == "start" || l["event"] == "stop");
    let end = match last {
        Some(l) if l["event"] == "stop" => {
            format!("it stopped: {}", l["why"].as_str().unwrap_or_default())
        }
        _ => "it ended with no stop line (killed)".to_owned(),
    };
    format!(
        "lane: the runner is not running and batch {} is open ({} change(s), {}; {end}) - make lane-start resumes it",
        b.id,
        b.changes.len(),
        b.state
    )
}

/// The hand-ins of `waiting` no runner serves that the wait owes the coordinator a line for (asked only with no runner, from phase
/// 2's base, 461 T56): none while a batch is open (its own death line, [`dead`], says it); else each not named under `unserved` by a
/// [`DEAD`] line since the last `start`, nor handed in before a `make lane-stop` since it.
#[must_use]
pub fn unserved(lane: &[serde_json::Value], waiting: &[HandIn]) -> Vec<HandIn> {
    if log::batches(lane).iter().any(Batch::open) {
        return Vec::new();
    }
    let since = lane
        .iter()
        .rposition(|l| l["event"] == "start")
        .map_or(0, |i| i + 1);
    let after = &lane[since..];
    let told = |c: &str| {
        after.iter().any(|l| {
            l["event"] == "owed"
                && l["why"] == DEAD
                && l["unserved"]
                    .as_array()
                    .is_some_and(|a| a.iter().any(|s| s == c))
        })
    };
    // a `make lane-stop` (or `NOW=1`) the runner's last stop since its start: the hand-ins before it stopped over on purpose
    let stopped = after
        .iter()
        .rev()
        .find(|l| l["event"] == "stop")
        .filter(|l| {
            l["why"]
                .as_str()
                .is_some_and(|w| w.starts_with("make lane-stop"))
        })
        .and_then(|l| l["utc"].as_str());
    waiting
        .iter()
        .filter(|h| !told(&h.commit) && stopped.is_none_or(|s| h.at.as_str() > s))
        .cloned()
        .collect()
}

/// The line the hand-ins no runner serves owe: each, and the runner's last line.
#[must_use]
pub fn unserved_line(lane: &[serde_json::Value], hs: &[HandIn]) -> String {
    let named: Vec<String> = hs
        .iter()
        .map(|h| {
            let short = h.commit.get(..10).unwrap_or(&h.commit);
            format!("{} {} ({short})", h.feature, h.tasks.join(","))
        })
        .collect();
    let last = lane
        .iter()
        .rev()
        .find(|l| l["event"] == "start" || l["event"] == "stop");
    let end = match last {
        Some(l) if l["event"] == "stop" => {
            format!("it stopped: {}", l["why"].as_str().unwrap_or_default())
        }
        Some(_) => "it ended with no stop line (killed)".to_owned(),
        None => "no runner has started".to_owned(),
    };
    format!(
        "lane: the runner is not running and {} hand-in(s) wait with no batch formed ({}; {end}) - make lane-start starts it",
        hs.len(),
        named.join(", ")
    )
}

/// The hand-ins on the lane of `common` that wait, read as `make lane` reads them (`lane.rs`'s `status`): the pool's log, the hand-in
/// refs (a done ref or a task branch) and the lane's log, then `origin/main` asked only of the waiting ones (a hand-in it holds, or whose every task it ticks, has landed:
/// `log::landed_on`, 461 T79), so a poll with
/// nothing waiting walks no history.
#[must_use]
pub fn waiting_on(common: &Path) -> Vec<HandIn> {
    let pool = log::lines_of(&common.join(l7r_shared::builder_queue::LOG));
    let all = log::hand_ins(&pool);
    if all.is_empty() {
        return all;
    }
    // kept by a done ref or a task branch (463 T156), a read that failed none as before
    let refs = l7r_shared::builder_queue::task_refs::commits(common).unwrap_or_default();
    // `origin/main` not yet asked: a hand-in it holds reads as waiting here, and is dropped below (the Stop rule's assembly, 461 T63)
    let lane = log::read(common);
    let waiting = l7r_shared::lane_log::waiting_unasked(&all, &refs, &lane);
    if waiting.is_empty() {
        return waiting;
    }
    let on_main = log::landed_on(common, "origin/main", &waiting, &lane);
    waiting
        .into_iter()
        .filter(|h| !on_main.contains(&h.commit))
        .collect()
}

/// The line a hold gone stale owes (461 T152): `h`, `bound` seconds old at `now` or of no readable age, with a batch of `lane` open
/// or one of `waiting` under it, and no [`HOLD`] line of `lane` yet for this hold (its `held_since`). None where the hold is young,
/// nothing waits under it (it delays no one's work, the Stop rule's reading), or it was said.
#[must_use]
pub fn held_stale(
    lane: &[serde_json::Value],
    h: &Hold,
    now: f64,
    bound: f64,
    waiting: &[HandIn],
) -> Option<String> {
    let said = |l: &serde_json::Value| l["why"] == HOLD && l["held_since"] == h.utc.as_str();
    if h.age_s(now).is_some_and(|s| s < bound) || lane.iter().any(said) {
        return None;
    }
    let mut under: Vec<String> = log::batches(lane)
        .iter()
        .filter(|b| b.open())
        .map(|b| format!("batch {} is open", b.id))
        .collect();
    if !waiting.is_empty() {
        under.push(format!("{} hand-in(s) wait", waiting.len()));
    }
    (!under.is_empty()).then(|| {
        format!(
            "lane: the lane is still HELD ({}) and {} under it, which no runner serves until it is released - make lane-release lifts the hold and starts the runner",
            h.said(now),
            under.join(" and ")
        )
    })
}

/// The lane's own lines of `all`: the correctness tier's (`"tier": "check"`, 461 T135) left out, so its runner's `start` and `stop`
/// lines are never read as the lane runner's death or restart. Its `owed` lines still wake the wait, read past the mark whole.
#[must_use]
pub fn lane_only(all: Vec<serde_json::Value>) -> Vec<serde_json::Value> {
    all.into_iter()
        .filter(|l| l["tier"] != crate::snapshot::TIER)
        .collect()
}

/// The `why` of each `stop` line of `lane` that ended its runner on an error (`work`'s `error: ...`), in order: an `idle`, a
/// `make lane-stop` or a hold's end is the lane's own and wakes no one.
fn error_stops(lane: &[serde_json::Value]) -> Vec<&str> {
    lane.iter()
        .filter(|l| l["event"] == "stop")
        .filter_map(|l| l["why"].as_str())
        .filter(|w| w.starts_with("error"))
        .collect()
}

/// THE WINDOW OF APPENDED WAKES (468 T45, [`SETTLE_S`]): whether every unread `owed` line past the read mark (`lane_wake`'s; read
/// here, the mark not moved) is a wake of reds appended to a fix-up (`appended`), the oldest written `settle` seconds or less before
/// `now`. A line of any other kind, a time that does not parse and a clock behind the line hold nothing.
fn settling(common: &Path, now: f64, settle: f64) -> bool {
    let owed = unread_owed(common);
    let oldest = owed
        .iter()
        .map(|l| {
            l["appended"]
                .is_array()
                .then(|| l7r_shared::iso::parse(l["utc"].as_str()?))
                .flatten()
        })
        .collect::<Option<Vec<f64>>>()
        .and_then(|ts| ts.into_iter().reduce(f64::min));
    oldest.is_some_and(|t| (0.0..settle).contains(&(now - t)))
}

/// The unread `owed` lines past the read mark of `common` (`lane_wake`'s; read here, the mark not moved) that owe an action, as
/// [`settling`] and the quiet wait ([`quiet::owes`], 477 T446) read them: none where the lane has no log.
fn unread_owed(common: &Path) -> Vec<serde_json::Value> {
    let d = l7r_shared::lane_wake::dir(common);
    let Ok(bytes) = std::fs::read(d.join(l7r_shared::lane_wake::FILE)) else {
        return Vec::new();
    };
    let from = std::fs::read_to_string(d.join(l7r_shared::lane_wake::MARK))
        .ok()
        .and_then(|t| t.trim().parse::<usize>().ok())
        .filter(|m| *m <= bytes.len())
        .unwrap_or(0);
    let rest = &bytes[from..];
    let end = rest.iter().rposition(|b| *b == b'\n').map_or(0, |e| e + 1);
    String::from_utf8_lossy(&rest[..end])
        .lines()
        .filter_map(|l| serde_json::from_str::<serde_json::Value>(l).ok())
        // 468 T129: a line that owes nothing, or one the runner moved to its own agent (468 T78), holds no window open nor shut
        .filter(|l| {
            l["event"] == "owed"
                && l[heartbeat::SHOWN] != true
                && l[INFO] != true
                && l[l7r_shared::lane_wake::agent::MOVED] != true
        })
        .collect()
}

/// THE LANE'S OWED LINES AS THE WATCHDOG READS THEM (477 T494): the `line` of each unread `owed` line of `common` ([`unread_owed`],
/// the mark not moved) where `make lane-wait` would end on them at `now` - one owes an action, no appended red holds the window
/// ([`settling`], at [`SETTLE_S`]), and under the quiet wait ([`quiet::on`]) one wakes it, `working` its [`quiet::Quiet::alive`].
#[must_use]
pub fn owing(common: &Path, now: f64, working: &dyn Fn() -> bool) -> Vec<String> {
    let unread = unread_owed(common);
    let quiet = || quiet::on(common) && !quiet::owes(&unread, &quiet::Quiet { alive: working });
    if settling(common, now, SETTLE_S) || !owes(common) || quiet() {
        return Vec::new();
    }
    unread
        .iter()
        .filter_map(|l| l["line"].as_str().map(str::to_owned))
        .collect()
}

/// The lines a wake on [`owing`] prints, taken as `make lane-wait` takes them (the mark moved, the `info` lines summed up ahead);
/// none where another reader took every line that owes first.
#[must_use]
pub fn take_owing(common: &Path) -> Vec<String> {
    let taken = take_unread_split(common);
    if taken.iter().any(|(_, info)| !info) {
        wake_lines(taken)
    } else {
        Vec::new()
    }
}

/// The lane's log's events that are a batch moving (468 T129, review f195): the landing runner's own steps - a batch formed, run,
/// run beside, fixed up, taken, landed, ejected, reverted, carried, snapshotted, moved, pushed, and a take of main. NOT the log's
/// other writers: `backup-push` (land's backup.rs, on every filing), the `knob` of `make tiers` and the sampler, `tree-held`, `hold`
/// and `release`, nor the correctness tier's lines (`"tier": "check"`, which [`lane_only`] leaves out before this is asked). A
/// stalled lane the session kept filing into wrote 2026-12-01T18:40:55Z's and 23:42:14Z's heartbeats over such lines alone; both
/// must still wake.
const MOVES: [&str; 14] = [
    "batch",
    "run",
    "beside",
    "fixup",
    "fixed",
    "taken",
    "landed",
    "eject",
    "revert",
    "carry",
    "snapshot",
    "move",
    "push",
    "take-main",
];

/// WHETHER THE LANE'S BATCHES STILL MOVE (468 T129): a line of `lane` whose event is one of [`MOVES`] - a batch's, a carry's, a
/// run's, a take of main - written within `bound` seconds of `now` ([`STALL_S`], the silence at which a live runner's batch is called
/// stalled). A heartbeat while batches move is written [`INFO`]: the GM's "heartbeat while batches move" kept out of the wakes.
/// Label: a DECISION, the easier route - the log's own times, no reading of the runner's processes; a log with no such line past the
/// bound wakes as ever, so lane-43's 12 hours (no line said) still wake. A line whose `utc` does not parse is no move.
fn moving(lane: &[serde_json::Value], now: f64, bound: f64) -> bool {
    lane.iter()
        .filter(|l| l["event"].as_str().is_some_and(|e| MOVES.contains(&e)))
        .filter_map(|l| l7r_shared::iso::parse(l["utc"].as_str()?))
        .any(|t| now - t < bound)
}

/// Seconds since the epoch as the owed list counts them: `now` floored, a clock before the epoch 0.
fn secs(now: f64) -> u64 {
    // a clock reading is whole seconds well inside u64; the cast floors it as the list's own `now` does
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a clock reading is whole seconds well inside u64, floored as the owed list's own now"
    )]
    let s = now.max(0.0) as u64;
    s
}

/// THE WAKES OUTSIDE THE LANE'S LOG (470 T114; the GM 2026-12-05: "I don't see any messages after 8:24am - did this entire thing
/// just not even start?!"): from 13:24Z on 2026-12-04 every handout was refused (develop lacked take-main repair r213's merge), the
/// coordinator stopped with `POOL_IDLE_OK`, no builder or agent ran, and this wait - the one thing armed - woke on nothing for 11
/// hours while develop moved and owed #158 came due. So each poll it also says, as its own lines and never written to the log:
///
/// - AN OWED ITEM COME DUE: an open item of the owed list (`l7r_shared::owed_due`, the escalation guard's rule) due now that was not
///   due as the wait started (`due_before`) - said once, since a wait armed again starts with it due. One due at the start the
///   session has seen, and the Stop rule names it each hold interval.
/// - A HANDOUT SERVED AGAIN: a handout refusal (`l7r_shared::base_refused`, 470 T108) this wait saw standing (`refused`) stands no
///   more - `develop` or `origin/main` moved - and the pool is idle (`Wait::pool_idle`: a tree free under the count, a pick), asked
///   once at that moment and the refusal then forgotten, so a builder freed later (which wakes the session itself) wakes nothing
///   here. A record already stale when the wait starts is the pool-idle Stop's, never a wake of every wait armed after it.
/// - A PICK OFFERED (468 T184, T185, [`offer`]): with no refusal standing, a pick or next pick `make builder-next` would offer
///   with no builder in flight, not offered as the wait started, that has stood `LANE_OFFER_GRACE_S` - the 10:03Z-12:33Z stall of
///   2026-12-05, when tasks had waited on landings and no refusal stood.
///
/// The moved pair is merged first with no side effect ([`pair`], the tier review's f226): every lane landing moves `origin/main`,
/// and a pair whose files that stopped the handout still conflict is recorded over the new tips and waited on, never a wake a
/// landing. No Stop block is added: the GM asked that this cost no extra turns or false alarms.
fn outside(
    w: &Wait,
    due_before: &BTreeSet<usize>,
    refused: &mut Option<Refused>,
    seen: &mut offer::Seen,
    drain: &drained::Seen,
) -> Vec<String> {
    let mut lines: Vec<String> = owed_due::due_open(w.common, secs((w.now)()))
        .into_iter()
        .filter(|(id, _)| !due_before.contains(id))
        .map(|(id, line)| {
            format!("owed: {line} is due - make owed lists it, make owed-done ID={id} closes it")
        })
        .collect();
    // 477 T446: a quiet wait's pick is the runner's and its drain the run list's landing ([`quiet`])
    if w.quiet.is_some() {
        return lines;
    }
    let served = served(w, refused);
    // 468 T184: a pick offered with no builder in flight, no refusal standing ([`offer`]); a refusal's end is [`served`]'s wake
    let offered = match (&served, refused.is_none(), w.offer) {
        (None, true, Some(o)) => seen.poll(&o, (w.now)()),
        _ => None,
    };
    lines.extend(served.into_iter().chain(offered));
    // 468 T275: the lane drained, asked only where nothing else wakes
    if lines.is_empty() {
        lines.extend(w.drained.and_then(|d| drain.poll(d)));
    }
    lines
}

/// A handout refusal this wait saw that stands no more (the pair moved), checked over the new pair first ([`pair`], f226): one that
/// still refuses there is recorded over it and kept, waking nothing; one that passes is forgotten and said where the pool is idle.
fn served(w: &Wait, refused: &mut Option<Refused>) -> Option<String> {
    if let Some(r) = base_refused::standing(w.common) {
        *refused = Some(r);
        return None;
    }
    let r = refused.take()?;
    let (develop, main) = base_refused::tips(w.common)?;
    if let Some(said) = pair::still_refused(w.common, &r, &develop, &main) {
        // the record unwritten costs one more check a poll, never a wake
        let _ = base_refused::record(w.common, &develop, &main, &said);
        *refused = Some(Refused {
            develop,
            main,
            said,
        });
        return None;
    }
    w.pool_idle
        .is_some_and(|idle| idle())
        .then(|| served_line(&r, &develop, &main))
}

/// The line a handout served again owes: what moved, from the pair the refusal was recorded over, and the command that names the pick.
fn served_line(r: &Refused, develop: &str, main: &str) -> String {
    let short = |s: &str| s.get(..10).unwrap_or(s).to_owned();
    let mut moved = Vec::new();
    if develop != r.develop {
        moved.push(format!("develop moved to {}", short(develop)));
    }
    if main != r.main {
        moved.push(format!("origin/main moved to {}", short(main)));
    }
    format!(
        "lane: the handout refused over develop {} and origin/main {} stands no more ({}) and a pool tree is free with a pick - make builder-next names it",
        short(&r.develop),
        short(&r.main),
        moved.join(", ")
    )
}

/// The wait itself: the owed lines past the mark once there are any, a dead runner's line written first where it is owed.
///
/// # Errors
///
/// The dead runner's line that could not be written.
pub fn wait(w: &Wait) -> Result<Vec<String>, String> {
    // when the runner was first seen gone over a batch it stranded; reset whenever it is seen again or nothing is stranded
    let mut since: Option<f64> = None;
    let stops_before = error_stops(&lane_only(log::read(w.common))).len();
    // 470 T114: the owed items due as the wait starts (the session has seen them) and a handout refusal standing now
    let due_before: BTreeSet<usize> = owed_due::due_open(w.common, secs((w.now)()))
        .into_iter()
        .map(|(id, _)| id)
        .collect();
    let mut refused = base_refused::standing(w.common);
    // 468 T184: the pick offered as the wait starts (the session has seen it)
    let mut seen = offer::Seen::start(w.offer.as_ref());
    // 468 T275: the lane idle as the wait starts (the session has seen it)
    let drain = drained::Seen::start(w.drained);
    // 477 T104: when the open repairs were last asked (never yet)
    let mut asked = f64::MIN;
    loop {
        // appended-red wakes alone, the oldest younger than the window, are held for another to join them (468 T45); lines that
        // owe nothing wait past the mark for one that owes an action, summed up before it (468 T129, [`INFO`])
        // 477 T446: a quiet wait ends only on a line owed the session, the list's landing or a stall nothing alive works
        // ([`quiet`]); the rest stay past the mark, printed ahead of the line that wakes it
        let quiet_owes = || {
            w.quiet
                .as_ref()
                .is_none_or(|q| quiet::owes(&unread_owed(w.common), q))
        };
        if !settling(w.common, (w.now)(), w.settle_s) && owes(w.common) && quiet_owes() {
            let taken = take_unread_split(w.common);
            // the prompt's reader may have taken the owing line between the two reads: nothing owed is no wake
            if taken.iter().any(|(_, info)| !info) {
                return Ok(wake_lines(taken));
            }
        }
        // 470 T114: what wakes the session from outside the lane's log - an owed item come due, a handout served again
        let outside = outside(w, &due_before, &mut refused, &mut seen, &drain);
        if !outside.is_empty() {
            let mut lines = wake_lines(take_unread_split(w.common));
            lines.extend(outside);
            return Ok(lines);
        }
        // a batch awaiting its fix-up past its own bound: said once, the runner alive or ended (461 T120)
        // 477 T104: the log whole, the correctness tier's lines kept, for the tier's freeze
        let full = log::read(w.common);
        let all = lane_only(full.clone());
        // THE RUNNER STOPPED ON AN ERROR WHILE THIS WAIT RAN (464 T67): its own `owed` line may have been shown first at a prompt,
        // which moves the same mark, and its `stopped` field tells the death, so nothing else would come - lane-24's runner stopped
        // at 21:45Z on 2026-11-29 and the wait blocked on. Said as the wait's own line, never written: the log already holds the stop
        // the lock asked once a poll, as every branch below reads it
        let alive = (w.alive)();
        if !alive {
            if let Some(why) = error_stops(&all).get(stops_before) {
                return Ok(vec![format!(
                    "lane: the runner stopped ({why}) - make lane shows the lane's state; make lane-start resumes it"
                )]);
            }
        }
        // 486 T12: a supervisor past its cap - either runner's - said once a gave-up line
        if let Some(fields) = gave_up(&full) {
            owe(w.common, &fields)?;
            continue;
        }
        if owe_awaiting(w, &all)? {
            continue;
        }
        let stranded = if alive {
            // a live runner's batch silent past the bound: said at once, no grace - the bound is the grace (461 T107)
            if let Some((b, quiet)) = stalled(&all, (w.now)(), w.stall_s) {
                let said = stalled_line(w.common, &b, quiet);
                owe(
                    w.common,
                    &json!({"batch": b.id, "why": STALLED, "line": said}),
                )?;
                continue;
            }
            None
        } else if let Some(h) = crate::hold::standing(w.common) {
            // A HELD LANE IS A STATED STATE (461 T152): no runner is the hold's doing, so neither a batch it left open nor the
            // hand-ins queued under it are said as a death; `make lane` and the prompt name the hold, and its release starts the
            // runner, whose lines wake this wait. A hold gone STALE over waiting work is said once ([`held_stale`]): the log and
            // the hand-ins are read only past the bound
            if h.age_s((w.now)()).is_none_or(|s| s >= w.hold_s) {
                let lane = lane_only(log::read(w.common));
                let waiting = w.waiting.map_or_else(Vec::new, |asked| asked());
                if let Some(line) = held_stale(&lane, &h, (w.now)(), w.hold_s, &waiting) {
                    owe(
                        w.common,
                        &json!({"why": HOLD, "held_since": h.utc, "line": line}),
                    )?;
                    continue;
                }
            }
            None
        } else {
            dead(&all)
                .map(|b| (json!({"batch": b.id}), dead_line(&all, &b)))
                .or_else(|| {
                    let hs = unserved(&all, &(w.waiting?)());
                    let shas: Vec<&str> = hs.iter().map(|h| h.commit.as_str()).collect();
                    (!hs.is_empty()).then(|| (json!({"unserved": shas}), unserved_line(&all, &hs)))
                })
        };
        if let Some((mut fields, line)) = stranded {
            let first = *since.get_or_insert((w.now)());
            if (w.now)() - first >= w.grace_s {
                fields["why"] = json!(DEAD);
                fields["line"] = json!(line);
                owe(w.common, &fields)?;
                continue;
            }
        } else {
            since = None;
            // THE HEARTBEAT (464 T160): main unmoved past its ceiling while the lane has work, said once a ceiling - asked
            // only here, with nothing stranded, so a death or unserved line that names the stall's cause is said first, after
            // its grace, and the heartbeat fills only the silence (464 T169, lane-45's f79); its lane work read only past the
            // ceiling
            if beat(w, &all)? {
                continue;
            }
            // 477 T104: the correctness tier frozen, else a repair no builder holds, past their own bounds
            if let Some(p) = &w.promotion {
                if promotion::step(w.common, p, &full, (w.now)(), &mut asked)? {
                    continue;
                }
            }
        }
        (w.sleep)(w.poll_s);
    }
}

/// The `why` of the `owed` line the wait writes for a supervisor's `gave-up` line (486 T12), with the line's `utc` the key of "said
/// once a gave-up".
pub const GAVE_UP: &str = "gave-up";

/// THE SUPERVISOR GAVE UP (486 T12, plan D9, US4 scenario 4): the `owed` fields for the first `gave-up` line of `full` (the lane's
/// log whole, either runner's supervisor) no `owed` line has said yet - its runner, its `utc` and its words; none where each is said.
#[must_use]
pub fn gave_up(full: &[serde_json::Value]) -> Option<serde_json::Value> {
    let said = |utc: &serde_json::Value| {
        full.iter()
            .any(|l| l["event"] == "owed" && l["why"] == GAVE_UP && l["gave_up"] == *utc)
    };
    let l = full
        .iter()
        .find(|l| l["event"] == runner::supervise::GAVE_UP && !said(&l["utc"]))?;
    Some(json!({"why": GAVE_UP, "gave_up": l["utc"], "runner": l["supervisor"], "line": l["line"]}))
}

/// A batch awaiting its fix-up past its own bound (461 T120): its `owed` line written, true where one was.
fn owe_awaiting(w: &Wait, all: &[serde_json::Value]) -> Result<bool, String> {
    let Some((b, waited, repair)) = awaiting(all, (w.now)(), w.fixup_stall_s) else {
        return Ok(false);
    };
    let said = awaiting_line(w.common, &b, waited, &repair);
    owe(
        w.common,
        &json!({"batch": b.id, "why": STALLED, "line": said}),
    )?;
    Ok(true)
}

/// One `owed` line of `fields` appended to the lane's log at this moment.
fn owe(common: &Path, fields: &serde_json::Value) -> Result<(), String> {
    log::append(
        common,
        &l7r_gate_core::record::repo::utc_now(),
        "owed",
        fields,
    )
}

/// The heartbeat's `owed` line written where one is owed ([`wait`]'s step, 464 T160): whether it was.
fn beat(w: &Wait, all: &[serde_json::Value]) -> Result<bool, String> {
    let Some(q) = heartbeat::quiet(w.common, (w.now)(), w.heartbeat_s) else {
        return Ok(false);
    };
    if q.said(all) {
        return Ok(false);
    }
    // 468 T145: its clock counted again from the oldest work's arrival, the ceiling said is the standing one's
    let Some(s) = heartbeat::standing(w.common, &q, (w.now)()).filter(|s| !s.quiet.said(all))
    else {
        return Ok(false);
    };
    let now = l7r_gate_core::record::repo::utc_now();
    let mut fields = s.fields();
    // 468 T129: while the lane's log still moves the lane works, not stalls - kept, no wake of its own
    if moving(all, (w.now)(), w.stall_s) {
        fields[INFO] = json!(true);
    }
    log::append(w.common, &now, "owed", &fields)?;
    Ok(true)
}

/// The tree whose queue and pool the wait's "pool idle" reads (the tier review's f225): the coordinator's
/// (`Layout::coordinator`), which the pool-idle Stop reads through the session's clone, as `dispatch::send` does - never the common
/// directory's parent, the main checkout, whose `tasks.md` lags the coordinator's filings.
pub(crate) fn pool_tree(common: &Path) -> std::path::PathBuf {
    l7r_shared::layout::Layout::from_common(common).coordinator()
}

/// The pool idle as the pool-idle Stop reads it, in [`pool_tree`], under no pause of the GM's (468 T140): a tree free under the
/// count and a pick - the asking [`Wait::pool_idle`] holds.
fn pool_idle(common: &Path) -> impl Fn() -> bool + '_ {
    move || {
        let tree = pool_tree(common);
        let builders = l7r_shared::builder_queue::builders(Some(&tree));
        l7r_shared::pool_hold::paused(common).is_none()
            && matches!(
                l7r_shared::builder_queue::idle(&tree, builders),
                l7r_shared::builder_queue::Verdict::Idle(_)
            )
    }
}

/// `l7r-gate lane wait`: [`wait`] with the standing seams - the hand-ins waiting asked where the lane serves hand-ins (the clone's
/// `hand-in-base` at `origin` or `staged`, 461 T56, T130; a `HAND_IN_BASE=` in the environment refused, exit 2) -
/// its lines printed, exit 0; a knob that is no number refused (exit 2), a line it could not write an error (exit 1).
#[must_use]
pub fn wait_cli(common: &Path, env: &dyn Fn(&str) -> Option<String>) -> Reply {
    // 461 T130: the base is the clone's switch record's, and the variable that was the knob is refused where it is given
    if let Some(why) = l7r_shared::tiers::env_refusal(env("HAND_IN_BASE").as_deref()) {
        return Reply {
            stdout: String::new(),
            stderr: format!("lane: {why}\n"),
            code: 2,
        };
    }
    let knobs = runner::knob(env, "LANE_WAIT_POLL_S", WAIT_POLL_S).and_then(|poll| {
        Ok((
            poll,
            runner::knob(env, "LANE_DEAD_GRACE_S", DEAD_GRACE_S)?,
            runner::knob(env, "LANE_STALL_S", STALL_S)?,
            runner::knob(env, "LANE_FIXUP_STALL_S", FIXUP_STALL_S)?,
            runner::knob(env, "LANE_HOLD_STALE_S", l7r_shared::lane_hold::STALE_S)?,
            runner::knob(env, heartbeat::KNOB, heartbeat::HEARTBEAT_S)?,
            runner::knob(env, "LANE_APPEND_SETTLE_S", SETTLE_S)?,
            runner::knob(env, "LANE_OFFER_GRACE_S", offer::GRACE_S)?,
            runner::knob(env, promotion::FROZEN_KNOB, promotion::FROZEN_S)?,
            runner::knob(env, promotion::UNHELD_KNOB, promotion::UNHELD_S)?,
        ))
    });
    let (
        poll_s,
        grace_s,
        stall_s,
        fixup_stall_s,
        hold_s,
        heartbeat_s,
        settle_s,
        offer_grace_s,
        frozen_s,
        unheld_s,
    ) = match knobs {
        Ok(k) => k,
        Err(stderr) => {
            return Reply {
                stdout: String::new(),
                stderr,
                code: 2,
            }
        }
    };
    let now = || {
        SystemTime::now()
            .duration_since(SystemTime::UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs_f64()
    };
    let sleep = |s: f64| std::thread::sleep(Duration::from_secs_f64(s.max(0.0)));
    // 486 T12: a supervisor in its grace after its runner's death holds its own lock - no dead-runner line beside its restart
    let alive =
        || runner::held(common) || runner::supervise::held(common, runner::supervise::Which::Lane);
    let waiting = || waiting_on(common);
    // 470 T114: the pool idle as the pool-idle Stop reads it
    let idle = pool_idle(common);
    // 468 T184: the pick offered with no builder in flight
    let pick = offer::pick(common);
    // 468 T275: the lane drained
    let idle_lane = || drained::idle(common, &pick);
    // 477 T104: the correctness tier's runner alive, and the repairs no builder holds
    let tier_alive = promotion::tier_alive_of(common);
    let unheld = promotion::unheld_of(common);
    let origin = l7r_shared::lane_wake::serves_hand_ins(&l7r_shared::tiers::hand_in_base(common));
    // 477 T446: the run list the runner's, only what the session owes ends the wait
    let working = || quiet::alive(common, Path::new("/proc"));
    let w = Wait {
        common,
        poll_s,
        grace_s,
        stall_s,
        fixup_stall_s,
        hold_s,
        heartbeat_s,
        settle_s,
        now: &now,
        sleep: &sleep,
        alive: &alive,
        waiting: origin.then_some(&waiting as &dyn Fn() -> Vec<HandIn>),
        pool_idle: Some(&idle),
        offer: Some(offer::Offer {
            pick: &pick,
            grace_s: offer_grace_s,
        }),
        drained: Some(&idle_lane),
        promotion: Some(promotion::Watch {
            frozen_s,
            unheld_s,
            tier_alive: &tier_alive,
            unheld: &unheld,
        }),
        quiet: quiet::on(common).then_some(quiet::Quiet { alive: &working }),
    };
    // 468 T260: a killed wait's trial tree removed as this one starts, each removal said on stderr
    let mut stderr = String::new();
    for l in pair::sweep(common) {
        let _ = writeln!(stderr, "{l}");
    }
    replied(stderr, wait(&w))
}

/// [`wait_cli`]'s reply: the wait's lines printed after `stderr`'s sweep lines, exit 0; its error, exit 1.
fn replied(stderr: String, got: Result<Vec<String>, String>) -> Reply {
    match got {
        Ok(lines) => {
            let mut stdout = String::new();
            for l in lines {
                let _ = writeln!(stdout, "{l}");
            }
            Reply {
                stdout,
                stderr,
                code: 0,
            }
        }
        Err(e) => Reply {
            stdout: String::new(),
            stderr: format!("{stderr}{e}\n"),
            code: 1,
        },
    }
}

#[cfg(test)]
mod tests;
