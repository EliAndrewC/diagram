// `l7r-gate lane wait`, behind `make lane-wait`: the coordinating session's wake-up. The session runs it in the background and ends
// its turn; the command exits once the lane owes the session something, and that exit wakes the session.
//
// It blocks until the lane's log holds an `owed` line past the read mark - a repair to hand out, an arbiter to ask - then prints
// those lines, moves the mark and exits 0. It has no time limit of its own, because a wake with nothing to do costs the session a
// turn. The mark is `l7r_lane::lane_wake`'s, which the prompt hook (`clone-sync-hooks`) reads too, so a wait killed early loses
// nothing and a line the prompt showed is not shown again.
//
// Some faults leave no `owed` line, because what would write one is dead, hung or held, or writes only lines that owe nothing. The
// wait looks for these itself and writes the `owed` line. Each line's fields say what it was about, so a wait started again does not
// repeat it:
//
// - A batch left open by a dead runner ([`dead`]). A killed runner writes nothing, and one that stopped on an error writes a `stop`
//   line that owes nothing. The fault must last [`DEAD_GRACE_S`] first, so that a runner still starting is not called dead.
// - Hand-ins that no runner serves ([`unserved`]), asked only where a hand-in starts the runner
//   (`l7r_lane::lane_wake::serves_hand_ins`): there, one still waiting past the grace means the runner died or never started. Where
//   the coordinator lands hand-ins by hand, waiting ones are normal and wake no one.
// - A batch gone silent under a live runner ([`stalled`]), as when a test hangs. The check is here and not in the stall watchdog
//   because that one reads a session's processes, not the lane's log.
// - A batch that has waited too long for its fix-up ([`awaiting`]), and a supervisor that gave up on its runner ([`gave_up`]).
// - A hold gone stale over waiting work ([`held_stale`]). While the lane is held, having no runner is no fault, so neither of the
//   first two is said. But the Stop rule and the prompt speak only when the session takes a turn, so a forgotten hold would leave
//   the work waiting with nothing to wake anyone.
// - A repair no builder holds ([`promotion`]). Promotion idle is the watchdog's to say (`crate::watchdog::idle`).
// - The heartbeat (`l7r_lane::lane_wake::heartbeat`), asked last: the lane's work has waited too long to reach `develop`, whatever
//   the cause. It is said again each time the limit passes, for as long as the stall lasts.
//
// A batch that is parked, by the `validation` switch or by the runner on an error, is silent on purpose and is no stall.
//
// Three things change what ends the wait:
//
// - An `owed` line marked `info` (`l7r_lane::lane_wake::INFO`), such as a landed batch, asks nothing of the session and ends no
//   wait. It goes in no wake at all: it stands in the lane's log.
// - Some wakes come from outside the lane's log ([`outside`]): an owed item come due, a pick newly offered, the lane drained.
// - While the runner works through a run list on its own, most lines are held back until one needs the session ([`quiet`]).
//
// The command line must stay exactly `<dir>/l7r-gate lane wait`, its settings read from the environment, because the stall watchdog
// recognizes a running wait by it (`waits_on_lane` in `rust/guard/run_state/src/guards/stall_watchdog_hooks/pass.rs`).

use std::collections::BTreeSet;
use std::fmt::Write as _;
use std::path::Path;

use l7r_gate_core::Reply;
use l7r_lane::lane_hold::Hold;
use l7r_lane::lane_wake::{heartbeat, INFO};
use l7r_lane::owed_due;
use serde_json::json;

use crate::lines::{STOPPED, UNPARKED};
use crate::locks::DEAD_GRACE_S;
use crate::log::{self, Batch, HandIn};
use crate::tier::lane_only;
use crate::waiting::waiting_on;
use crate::{ask, batch_ref, locks, offer, real, supervised};

pub mod drained;
mod owed_now;
pub mod promotion;
pub mod quiet;
pub mod seen;
// One poll of the wait, a module of its own because the watchdog steps it too.
pub mod step;

// GUESS knob (`LANE_WAIT_POLL_S`): the wait's period, and so the longest a line waits to wake the coordinator. It is short against a
// gate of minutes; each tick probes the runner's lock and reads the log.
pub const WAIT_POLL_S: f64 = 5.0;
// GUESS knob (`LANE_STALL_S`): how long a live runner's open batch may write no line before the wait says it stalled. 45 minutes is
// 1.6 times the slowest honest attempt measured, 28.5 minutes. A hung test is ended sooner by the checks' own ceiling
// (`L7R_RUST_CEILING_MS`, 15 minutes), so this one is for what that ceiling does not end: a build, a claims round, a push.
pub const STALL_S: f64 = 45.0 * 60.0;
// GUESS knob (`LANE_FIXUP_STALL_S`): how long an open batch may await its fix-up builder's commit before the wait says so, once.
// Such a batch is waiting, not stalled, so neither [`STALL_S`] nor a dead runner's line covers it. It needs a limit because the
// request for the fix-up may be the last line the lane writes: a builder never briefed, or one that died, would leave the batch open
// and every later hand-in stuck behind it with nothing said. The three hours rest on no measurement.
pub const FIXUP_STALL_S: f64 = 3.0 * 60.0 * 60.0;
// GUESS knob (`LANE_APPEND_SETTLE_S`): how long an unread wake for reds appended to a fix-up (an `owed` line with `appended`) is held
// for another to join it, counted from the oldest held ([`settling`]). At a gate's end the last reds and the tier review's reply
// come as two such lines, 7 to 23 s apart where measured, and would wake the session twice. The cost is that the session hears of an
// appended red up to this much later; the repair entry itself is amended at once.
pub const SETTLE_S: f64 = 30.0;
// The `why` of the `owed` line written for a dead runner, by which the wait knows it has said so.
pub const DEAD: &str = "runner";
// The `why` of the `owed` line written for a stalled batch, by which the wait knows it has said so.
pub const STALLED: &str = "stalled";
// The `why` of the `owed` line written for a stale hold. With the line's `held_since` it tells the wait that this hold has been said.
pub const HOLD: &str = "hold";

// What one wait reads and calls, handed in so that a test can drive it on a clock of its own.
pub struct Wait<'a> {
    pub common: &'a Path,
    pub poll_s: f64,
    pub grace_s: f64,
    // [`STALL_S`], or its knob.
    pub stall_s: f64,
    // [`FIXUP_STALL_S`], or its knob.
    pub fixup_stall_s: f64,
    // `lane_hold::STALE_S`, or its knob `LANE_HOLD_STALE_S`: the age at which a hold over waiting work wakes the session.
    pub hold_s: f64,
    // `l7r_lane::lane_wake::heartbeat::HEARTBEAT_S`, or its knob `LANE_HEARTBEAT_S`: how long the lane's work may wait to reach
    // `develop` before the wait says so, and says it again.
    pub heartbeat_s: f64,
    // [`SETTLE_S`], or its knob `LANE_APPEND_SETTLE_S`.
    pub settle_s: f64,
    // Seconds since the epoch.
    pub now: &'a dyn Fn() -> f64,
    // The fields of the heartbeat's `owed` line where one is due and not said, asked of a child; none where the wait reads it itself.
    pub heartbeat: Option<&'a dyn Fn() -> Option<serde_json::Value>>,
    pub sleep: &'a dyn Fn(f64),
    // Whether a runner holds the lane's lock, or a supervisor is about to start one again.
    pub alive: &'a dyn Fn() -> bool,
    // The hand-ins waiting ([`waiting_on`]); none where a hand-in does not start the runner, since waiting is then no fault.
    pub waiting: Option<&'a dyn Fn() -> Vec<HandIn>>,
    // What `make builder-next` would offer with no builder in flight, and how long a new offer must stand before it wakes the
    // session ([`offer`]); none in a test that does not ask it.
    pub offer: Option<offer::Offer<'a>>,
    // Gives the `origin/main` tip the lane is idle over, none where it is not idle ([`drained::idle`]); none in a test that does not
    // ask it.
    pub drained: Option<&'a dyn Fn() -> Option<String>>,
    // The briefs of the session's agents at work, whose owed items are left to them (`l7r_lane::owed_due::due_idle`).
    pub briefs: &'a dyn Fn() -> Vec<String>,
    // The repairs no builder holds ([`promotion`]); none in a test that does not ask it.
    pub promotion: Option<promotion::Watch<'a>>,
    // Set where the runner works a run list on its own ([`quiet::on`]): the wait then ends only for what the session owes, the list's
    // landing, or a stall that nothing alive is working on ([`quiet`]).
    pub quiet: Option<quiet::Quiet<'a>>,
}

// The open batch a dead runner left, where nothing has told the coordinator yet. The caller asks only once no runner holds the lock.
//
// It counts as told where an `owed` line since the last `start` is a [`DEAD`] line, or is the runner's own line saying that it
// stopped with this batch open ([`STOPPED`]); a death line after that one would wake the coordinator twice for one stop. No other
// line of the batch counts: a runner owes a line for a red attempt and goes on to the next, so one killed after that has left an
// open batch that no line explains.
#[must_use]
pub fn dead(lane: &[serde_json::Value]) -> Option<Batch> {
    let since = lane
        .iter()
        .rposition(|l| l["event"] == "start")
        .map_or(0, |i| i + 1);
    // a runner that asks for a fix-up ends idle on purpose, so its batch is no death
    let open = log::batches(lane).pop().filter(Batch::open)?;
    let open = Some(open).filter(|b| b.state != log::BatchState::Fixing)?;
    // nor is a batch awaiting its tier review
    let open = Some(open).filter(|b| b.state != log::BatchState::Reviewing)?;
    let told = lane[since..].iter().any(|l| {
        l["event"] == "owed"
            && (l["why"] == DEAD || (l["batch"] == open.id.as_str() && l[STOPPED] == true))
    });
    (!told).then_some(open)
}

// The live runner's open batch that has written no line for `bound` seconds at `now`, with its silence in seconds, where no
// [`STALLED`] line has said so. An `owed` line does not break the silence. A line whose `utc` does not parse, or a clock behind it,
// is quiet.
//
// The silence counts from the runner's last `start` where that is later than the batch's last line, because a runner resuming a
// batch writes no line of it until its carries end: counted from the batch's line alone, a batch that had lain stopped would read as
// stalled at once, and the coordinator would be told to end a healthy run. A parked batch taken up again ([`UNPARKED`]) is resumed
// the same way, so it counts from that move.
#[must_use]
pub fn stalled(lane: &[serde_json::Value], now: f64, bound: f64) -> Option<(Batch, f64)> {
    let at = |l: &serde_json::Value| l7r_os::iso::parse(l["utc"].as_str()?);
    let open = log::batches(lane).pop().filter(Batch::open)?;
    // a batch awaiting its fix-up is waiting, not silent, and has a bound of its own ([`awaiting`])
    let open = Some(open).filter(|b| b.state != log::BatchState::Fixing)?;
    let open = Some(open).filter(|b| b.state != log::BatchState::Reviewing)?;
    let last = open.lines.iter().rposition(|l| l["event"] != "owed")?;
    let started = lane
        .iter()
        .rev()
        .find(|l| l["event"] == "start" || l["move"] == UNPARKED);
    let from = at(&open.lines[last])?.max(started.and_then(at).unwrap_or(f64::MIN));
    let told = open.lines[last..]
        .iter()
        .any(|l| l["why"] == STALLED && !at(l).is_some_and(|t| t < from));
    (now - from >= bound && !told).then_some((open, now - from))
}

// The open batch that has awaited its fix-up's commit for `bound` seconds at `now` ([`FIXUP_STALL_S`]), with its wait in seconds and
// its repair entry's id, where no [`STALLED`] line has said so since its `fixup` line. It holds whether or not a runner lives, since
// the runner may end idle while the builder works. A `fixup` line whose `utc` does not parse is quiet.
#[must_use]
pub fn awaiting(lane: &[serde_json::Value], now: f64, bound: f64) -> Option<(Batch, f64, String)> {
    let open = log::batches(lane).pop()?;
    let asked = open.lines.iter().rposition(|l| l["event"] == "fixup")?;
    let from = l7r_os::iso::parse(open.lines[asked]["utc"].as_str()?)?;
    let told = open.lines[asked..].iter().any(|l| l["why"] == STALLED);
    let repair = open.lines[asked]["repair"].as_str().unwrap_or_default();
    (open.state == log::BatchState::Fixing && now - from >= bound && !told)
        .then(|| (open.clone(), now - from, repair.to_owned()))
}

// The line a batch long awaiting its fix-up owes: the batch, its wait, its entry and its ref, and what to look for.
#[must_use]
pub fn awaiting_line(common: &Path, b: &Batch, waited: f64, repair: &str) -> String {
    // the ref is read, not assumed empty: a builder may have moved it to something the lane does not take, and the line must say so
    let asked = b.lines.iter().rev().find(|l| l["event"] == "fixup");
    let holds = batch_ref::holds(common, asked.unwrap_or(&serde_json::Value::Null), &b.id);
    format!(
        "lane: batch {} has awaited its fix-up builder's commit for {:.0} minutes (repair {repair}, kind fixup): {holds} Nothing joins the batch, and no later hand-in lands, until that commit arrives",
        b.id,
        waited / 60.0,
    )
}

// The line a stalled batch owes: the batch, its silence, its state and its newest attempt file under `common` (by name: an attempt's
// is `<batch>-<n>.log`, a carry's `<batch>-carry-<sha>.log`), and what to do.
#[must_use]
pub fn stalled_line(common: &Path, b: &Batch, quiet: f64) -> String {
    let prefix = format!("{}-", b.id);
    let newest = std::fs::read_dir(common.join(log::DIR).join(ask::ATTEMPTS))
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| e.file_name().to_string_lossy().starts_with(&prefix))
        .filter_map(|e| Some((e.metadata().ok()?.modified().ok()?, e.path())))
        .max();
    let file = newest.map_or("none yet".to_owned(), |(_, p)| p.display().to_string());
    format!(
        "lane: batch {} has written no line for {:.0} minutes ({}) with the runner alive - its attempt file: {file}; read its tail \
         for the step that hangs, and make lane-stop NOW=1 TIER=lane ends the batch (resumed at the next make lane-start)",
        b.id,
        quiet / 60.0,
        b.state
    )
}

// The line a dead runner's batch owes: the batch, its changes, the runner's last stop (none where it was killed) and the command.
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

// The hand-ins of `waiting` that no runner serves and that the coordinator has not been told of. The caller asks only with no runner
// alive, and only where a hand-in starts one.
//
// None while a batch is open: they wait behind that batch, whose own lines say what it waits for. A hand-in counts as told once a
// [`DEAD`] line since the last `start` names its commit under `unserved`. The commit is the key because a runner that fails to start
// writes no `start` line, and a later hand-in whose start fails too must still be said. `unserved` is a field of its own because a
// commit named under one the log reads as a batch's (`changes`, `set`, `landed`, `ejected`) would no longer count as waiting.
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
    // hand-ins older than a `make lane-stop` are left out: the coordinator stopped the runner over them on purpose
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

// The line the hand-ins no runner serves owe: each, and the runner's last line.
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

// The line a stale hold owes: `h` is `bound` seconds old at `now`, or its age cannot be read, a batch of `lane` is open or a hand-in
// is `waiting` under it, and no [`HOLD`] line has named this hold (by its `held_since`). A hold with nothing waiting under it delays
// no one and owes nothing.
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

// The `why` of each `stop` line of `lane` that ended its runner on an error, in order. An idle stop, a `make lane-stop` and a hold's
// end are left out, as the lane's normal ends, which wake no one.
fn error_stops(lane: &[serde_json::Value]) -> Vec<&str> {
    lane.iter()
        .filter(|l| l["event"] == "stop")
        .filter_map(|l| l["why"].as_str())
        .filter(|w| w.starts_with("error"))
        .collect()
}

// Whether the unread `owed` lines are all wakes for reds appended to a fix-up (`appended`), the oldest less than `settle` seconds old
// at `now`, so that the wait should hold them for another to join ([`SETTLE_S`]). Any other line, a time that does not parse or a
// clock behind the line ends the holding.
fn settling(common: &Path, now: f64, settle: f64) -> bool {
    let owed = unread_owed(common);
    let oldest = owed
        .iter()
        .map(|l| {
            l["appended"]
                .is_array()
                .then(|| l7r_os::iso::parse(l["utc"].as_str()?))
                .flatten()
        })
        .collect::<Option<Vec<f64>>>()
        .and_then(|ts| ts.into_iter().reduce(f64::min));
    oldest.is_some_and(|t| (0.0..settle).contains(&(now - t)))
}

// The `owed` lines of `common` past the read mark that ask something of the session, the mark not moved; none where the lane has no
// log.
fn unread_owed(common: &Path) -> Vec<serde_json::Value> {
    let d = l7r_text::names::lane_dir(common);
    let Some((unread, _)) = l7r_lane::lane_wake::past_mark(&d) else {
        return Vec::new();
    };
    let lines: Vec<serde_json::Value> = String::from_utf8_lossy(&unread)
        .lines()
        .filter_map(|l| serde_json::from_str(l).ok())
        .collect();
    let mut after = lines.as_slice();
    lines
        .iter()
        // a search for a red's cause that is over asks nothing: its end has a line of its own
        .filter(|l| {
            after = &after[1..];
            !quiet::searched(l, after)
        })
        // a line that owes nothing, or one the runner gave to an agent of its own, asks nothing of the session, so it neither keeps
        // appended reds waiting ([`settling`]) nor ends a quiet wait
        .filter(|l| {
            l["event"] == "owed"
                && l[heartbeat::SHOWN] != true
                && l[INFO] != true
                && l[l7r_lane::lane_wake::agent::MOVED] != true
        })
        .cloned()
        .collect()
}

// The events of the lane's log that show a batch moving: the landing runner's own steps. The log's other writers are left out - a
// filing's `backup-push`, the `knob` of `make tiers`, `tree-held`, `hold` and `release` - because they go on while a lane is
// stalled, and counting them would keep a stalled lane's heartbeat from waking the session. The correctness tier's lines are already
// left out by [`lane_only`].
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

// Whether the lane's batches still move: whether `lane` holds a line of [`MOVES`] written within `bound` seconds of `now`. The
// heartbeat uses it to tell a lane that is slow but working, which should not wake the session, from one that has stopped. It reads
// the log's own times, not the runner's processes. A line whose `utc` does not parse is no move.
fn moving(lane: &[serde_json::Value], now: f64, bound: f64) -> bool {
    lane.iter()
        .filter(|l| l["event"].as_str().is_some_and(|e| MOVES.contains(&e)))
        .filter_map(|l| l7r_os::iso::parse(l["utc"].as_str()?))
        .any(|t| now - t < bound)
}

// `now` in whole seconds since the epoch, as the owed list counts them; a clock before the epoch reads 0.
fn secs(now: f64) -> u64 {
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a clock reading is whole seconds well inside u64, floored as the owed list's own now"
    )]
    let s = now.max(0.0) as u64;
    s
}

// The line that says the owed item `id`, `item` its words, is due.
#[must_use]
pub fn due_line(id: usize, item: &str) -> String {
    format!("owed: {item} is due - make owed lists it, make owed-done ID={id} closes it")
}

// The wakes that come from outside the lane's log. Without them the session can sleep for hours while work it could start stands
// ready, since the log says nothing of any of them. They are printed as the wait's own lines and never written to the log:
//
// - An open item of the owed list come due since the wait started that no running work takes on (`l7r_lane::owed_due`). One already due at
//   the start is left out: the session has seen it, and the Stop rule names it. `owed` holds those items and each one said since, in their
//   words, so that a step after this one says an item again only where it was given new words or a new time.
// - A pick that `make builder-next` newly offers with no builder in flight, once it has stood a while ([`offer`]).
// - The lane drained, asked only where nothing else wakes ([`drained`]).
//
// The watchdog steps the wait on past what it said, so each is said once here, and not at every step for as long as it holds.
// PROCESS: `COORDINATOR_KEPT_AWAKE.desk_answers_first`
fn outside(
    w: &Wait,
    owed: &mut BTreeSet<String>,
    seen: &mut offer::Seen,
    drain: &mut drained::Seen,
) -> Vec<String> {
    let mut lines: Vec<String> = owed_due::due_idle(w.common, secs((w.now)()), w.briefs)
        .into_iter()
        .filter(|(_, item)| owed.insert(item.clone()))
        .map(|(id, item)| due_line(id, &item))
        .collect();
    // a quiet wait leaves the picks to the runner and hears of the run list's landing, not of the lane draining ([`quiet`])
    if w.quiet.is_some() {
        return lines;
    }
    lines.extend(w.offer.and_then(|o| seen.poll(&o, (w.now)())));
    if lines.is_empty() {
        lines.extend(w.drained.and_then(|d| drain.poll(d)));
    }
    lines
}

// The wait itself: a [`step::Waiter`] stepped until it gives lines to wake the session with, sleeping one poll between steps.
//
// # Errors
//
// An `owed` line of the wait's own that could not be written.
// PROCESS: `COORDINATOR_KEPT_AWAKE.lane_wait_running`
pub fn wait(w: &Wait) -> Result<Vec<String>, String> {
    let mut waiter = step::Waiter::start(w);
    loop {
        if let Some(lines) = waiter.step(w)? {
            return Ok(lines);
        }
        (w.sleep)(w.poll_s);
    }
}

// The `why` of the `owed` line written for a supervisor's `gave-up` line. With that line's `utc` it tells the wait it has said so.
pub const GAVE_UP: &str = "gave-up";

// The fields of the `owed` line for the first `gave-up` line of `full` that none has been written for; none where each has. `full` is
// the lane's log whole, because the supervisor of either runner may give up.
#[must_use]
pub fn gave_up(full: &[serde_json::Value]) -> Option<serde_json::Value> {
    let said = |utc: &serde_json::Value| {
        full.iter()
            .any(|l| l["event"] == "owed" && l["why"] == GAVE_UP && l["gave_up"] == *utc)
    };
    let l = full
        .iter()
        .find(|l| l["event"] == supervised::GAVE_UP && !said(&l["utc"]))?;
    Some(json!({"why": GAVE_UP, "gave_up": l["utc"], "runner": l["supervisor"], "line": l["line"]}))
}

// Appends one `owed` line of `fields` to the lane's log, stamped now.
fn owe(common: &Path, fields: &serde_json::Value) -> Result<(), String> {
    log::append(
        common,
        &l7r_gate_core::record::repo::utc_now(),
        "owed",
        fields,
    )
}

// Writes the heartbeat's `owed` line where one is due; whether it did.
fn beat(w: &Wait, all: &[serde_json::Value], full: &[serde_json::Value]) -> Result<bool, String> {
    // the watchdog's line of promotion idle already wakes the session over the same work
    if crate::watchdog::idle::said_since(w.common, full) {
        return Ok(false);
    }
    let own = || {
        let stall = heartbeat::stall(w.common, (w.now)(), w.heartbeat_s);
        Some(stall.filter(|s| !s.quiet.said(all))?.fields())
    };
    let Some(mut fields) = w.heartbeat.map_or_else(own, |asked| asked()) else {
        return Ok(false);
    };
    let now = l7r_gate_core::record::repo::utc_now();
    // a lane whose log still moves is working, and promotion under a hold of its own rests by choice: the line is kept but wakes no one
    if moving(all, (w.now)(), w.stall_s) || stopped(w.common) {
        fields[INFO] = json!(true);
    }
    log::append(w.common, &now, "owed", &fields)?;
    Ok(true)
}

// Whether a recorded lane hold under `common` holds promotion (`deliberate::held`), whose alarms the heartbeat and the unheld repairs are:
// the one says work waits to reach `develop`, and promotion's runner hands the other out. Their lines are then written [`INFO`] and wake no
// one. A pause of the pool is no such hold, since it stops handouts and not the lane.
// PROCESS: `COORDINATOR_KEPT_AWAKE.deliberate_stop`
pub(crate) fn stopped(common: &Path) -> bool {
    l7r_lane::deliberate::held(common, l7r_lane::deliberate::Tier::Promotion)
}

// `l7r-gate lane wait`: [`wait`] over the live clone, its lines printed and exit 0. A knob that is no number is refused with exit 2,
// and a line it could not write is exit 1.
#[must_use]
pub fn wait_cli(common: &Path, env: &dyn Fn(&str) -> Option<String>) -> Reply {
    // the hand-in base is a recorded switch of the clone, so one given in the environment is refused rather than ignored
    if let Some(why) = l7r_lane::tiers::env_refusal(env("HAND_IN_BASE").as_deref()) {
        return Reply {
            stdout: String::new(),
            stderr: format!("lane: {why}\n"),
            code: 2,
        };
    }
    let reads = Reads {
        pick: &offer::pick(common),
        unheld: &promotion::unheld_of(common),
        waiting: &|| waiting_on(common),
        builds: &|| quiet::builds(common, &real::proc()),
        // a hand-run wait knows no transcript
        briefs: &Vec::new,
        heartbeat: None,
    };
    match live(common, env, &reads, &mut |w| wait(w)) {
        Ok(got) => replied(got),
        Err(stderr) => Reply {
            stdout: String::new(),
            stderr,
            code: 2,
        },
    }
}

// The readings of [`live`]'s wait that rank the open tasks or read both logs. `make lane-wait` makes them itself; the watchdog, which
// lives for days, asks each of a child (`crate::watchdog::apart`).
pub struct Reads<'a> {
    // What the pool would be offered with no builder in flight ([`offer::pick`]).
    pub pick: &'a dyn Fn() -> Vec<String>,
    // The repairs no builder holds ([`promotion::unheld_of`]).
    pub unheld: &'a dyn Fn() -> Vec<promotion::Open>,
    // The hand-ins waiting on the lane ([`waiting_on`]).
    pub waiting: &'a dyn Fn() -> Vec<HandIn>,
    // Whether a builder the runner started lives ([`quiet::builds`]).
    pub builds: &'a dyn Fn() -> bool,
    // [`Wait::briefs`].
    pub briefs: &'a dyn Fn() -> Vec<String>,
    // [`Wait::heartbeat`].
    pub heartbeat: Option<&'a dyn Fn() -> Option<serde_json::Value>>,
}

// Calls `f` with the [`Wait`] that `make lane-wait` runs on, over the live clone: its knobs read from `env`, its other readings taken
// from `common`, or by `reads`. The watchdog calls it too, so that both step the same wait ([`step::Waiter`]).
//
// # Errors
//
// A knob of `env` that is no number, in `locks::knob`'s words.
pub fn live<R>(
    common: &Path,
    env: &dyn Fn(&str) -> Option<String>,
    reads: &Reads,
    f: &mut dyn FnMut(&Wait) -> R,
) -> Result<R, String> {
    // a log is parsed on several threads, and each new thread's own arena would keep what its part took
    l7r_os::arena::cap();
    let knobs = locks::knob(env, "LANE_WAIT_POLL_S", WAIT_POLL_S).and_then(|poll| {
        Ok((
            poll,
            locks::knob(env, "LANE_DEAD_GRACE_S", DEAD_GRACE_S)?,
            locks::knob(env, "LANE_STALL_S", STALL_S)?,
            locks::knob(env, "LANE_FIXUP_STALL_S", FIXUP_STALL_S)?,
            locks::knob(env, "LANE_HOLD_STALE_S", l7r_lane::lane_hold::STALE_S)?,
            locks::knob(env, heartbeat::KNOB, heartbeat::HEARTBEAT_S)?,
            locks::knob(env, "LANE_APPEND_SETTLE_S", SETTLE_S)?,
            locks::knob(env, "LANE_OFFER_GRACE_S", offer::GRACE_S)?,
            locks::knob(env, promotion::UNHELD_KNOB, promotion::UNHELD_S)?,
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
        unheld_s,
    ) = knobs?;
    // a supervisor holds its own lock while it waits to restart a dead runner, so no death is said beside its restart
    let alive = || locks::held(common) || supervised::held(common, supervised::Which::Lane);
    let idle_lane = || drained::idle(common, reads.pick);
    let origin = l7r_lane::lane_wake::serves_hand_ins(&l7r_lane_facts::knobs::hand_in_base(common));
    let working = || quiet::alive(common, reads.builds);
    let searches = || quiet::searches(common);
    let unvalidated = || quiet::unvalidated(common);
    let w = Wait {
        common,
        poll_s,
        grace_s,
        stall_s,
        fixup_stall_s,
        hold_s,
        heartbeat_s,
        heartbeat: reads.heartbeat,
        settle_s,
        now: &real::now,
        sleep: &real::sleep,
        alive: &alive,
        waiting: origin.then_some(reads.waiting),
        offer: Some(offer::Offer {
            pick: reads.pick,
            grace_s: offer_grace_s,
        }),
        drained: Some(&idle_lane),
        briefs: reads.briefs,
        promotion: Some(promotion::Watch {
            unheld_s,
            unheld: reads.unheld,
        }),
        quiet: quiet::on(common).then_some(quiet::Quiet {
            alive: &working,
            searches: &searches,
            unvalidated: &unvalidated,
        }),
    };
    Ok(f(&w))
}

// [`wait_cli`]'s reply: the wait's lines on stdout and exit 0, or its error on stderr and exit 1.
fn replied(got: Result<Vec<String>, String>) -> Reply {
    match got {
        Ok(lines) => {
            let mut stdout = String::new();
            for l in lines {
                let _ = writeln!(stdout, "{l}");
            }
            Reply {
                stdout,
                stderr: String::new(),
                code: 0,
            }
        }
        Err(e) => Reply {
            stdout: String::new(),
            stderr: format!("{e}\n"),
            code: 1,
        },
    }
}

#[cfg(test)]
mod tests;
