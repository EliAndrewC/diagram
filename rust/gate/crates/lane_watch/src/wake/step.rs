// PROCESS: `COORDINATOR_KEPT_AWAKE.lane_wait_running`
// PROCESS: `COORDINATOR_KEPT_AWAKE.watchdog_idle_wake`
//
// One poll of the wait: writes the lines the wait owes (a dead runner's, a stall's, the heartbeat's, a stale hold's, an
// unheld repair's) and gives the lines that wake the session. It is apart from [`super::wait`] so that the coordinator's watchdog
// (`crate::watchdog`) steps the same wait. One process then gives a session all its wakes. Two would both fire for the same line,
// and the record of one that had died could still pass at the Stop for a wake that is coming.

use std::collections::BTreeSet;

use l7r_lane::lane_wake::{owes, take_unread};
use l7r_lane::owed_due;
use serde_json::json;

use super::{
    beat, dead, dead_line, drained, error_stops, held_stale, outside, owe, owed_now, promotion,
    quiet, secs, seen, settling, stalled, stalled_line, unread_owed, unserved, unserved_line, Wait,
    DEAD, HOLD, STALLED,
};
use crate::lines::runner_parked;
use crate::offer;
use crate::tier::lane_only;

// How the line for a runner's error stop opens ([`stop_line`]).
const STOP_HEAD: &str = "lane: the runner stopped (error: ";
// How that line closes.
const STOP_TAIL: &str = ") - make lane shows the lane's state; make lane-start resumes it";

// The line the wait says a runner's error stop by, `why` its `stop` line's (`error: ...`).
#[must_use]
pub fn stop_line(why: &str) -> String {
    format!("lane: the runner stopped ({why}{STOP_TAIL}")
}

// The line that the runner's error stop in `line` says again, where [`stop_line`] made `line`. A runner that stops on its own
// `owed` line (`stopped` in `rust/gate/crates/lane_batch/src/run/attempt.rs`) gives that line as its error, so the session would
// hear it twice.
#[must_use]
pub fn restated(line: &str) -> Option<&str> {
    line.strip_prefix(STOP_HEAD)?.strip_suffix(STOP_TAIL)
}

// What a wait carries from one poll to the next.
pub struct Waiter {
    // When the runner was first seen gone over a batch it stranded; reset whenever it is seen again or nothing is stranded.
    since: Option<f64>,
    // The runner's error stops told of: those before the wait started, and each it said since.
    stops_told: usize,
    // The owed items told of, in their words: those due as the wait started, which the session has seen, and each it said since.
    owed_told: BTreeSet<String>,
    // What was offered as the wait started, and what of it was said since.
    seen: offer::Seen,
    // The `origin/main` tip that the lane was last known idle over, if any.
    drain: drained::Seen,
    // The lane's log, followed from poll to poll.
    log: seen::Seen,
    // When the open repairs were last asked; `f64::MIN` for never.
    asked: f64,
    // When the heartbeat was last asked; `f64::MIN` for never. It is asked at most once each `promotion::ASK_S`, since reading
    // its stall calls git several times.
    beat_asked: f64,
}

impl Waiter {
    // The wait's state as it starts over `w`.
    #[must_use]
    pub fn start(w: &Wait) -> Self {
        let mut log = seen::Seen::of(w.common);
        Self {
            since: None,
            stops_told: error_stops(&lane_only(log.read())).len(),
            owed_told: owed_due::due_open(w.common, secs((w.now)()))
                .into_iter()
                .map(|(_, item)| item)
                .collect(),
            seen: offer::Seen::start(w.offer.as_ref()),
            drain: drained::Seen::start(w.drained),
            log,
            asked: f64::MIN,
            beat_asked: f64::MIN,
        }
    }

    // One poll: the lines to wake the session with, or none where the wait sleeps until the next poll. After writing a line it
    // reads the log again at once, since that line may be what wakes.
    //
    // # Errors
    //
    // A line of the lane's log that could not be written.
    pub fn step(&mut self, w: &Wait) -> Result<Option<Vec<String>>, String> {
        loop {
            // appended reds that stand alone are held a while for others to join them (`settling`), and lines that owe nothing
            // (`INFO`) wait past the mark for one that asks something. A quiet wait ends only on the lines `quiet` names, and the
            // rest stay past the mark. When a line wakes, every other that asks something is printed with it, in the log's order,
            // and those that owe nothing are passed over
            let quiet_owes = || {
                w.quiet
                    .as_ref()
                    .is_none_or(|q| quiet::owes(&unread_owed(w.common), q))
            };
            if !settling(w.common, (w.now)(), w.settle_s) && owes(w.common) && quiet_owes() {
                let taken = take_unread(w.common);
                // the prompt's reader may have taken the owing line between the two reads: nothing owed is no wake
                if !taken.is_empty() {
                    return Ok(Some(taken));
                }
            }
            // what wakes the session from outside the lane's log
            let outside = outside(w, &mut self.owed_told, &mut self.seen, &mut self.drain);
            if !outside.is_empty() {
                let mut lines = take_unread(w.common);
                lines.extend(outside);
                return Ok(Some(lines));
            }
            // The lock and the hold are asked once a poll, for every branch below. The hand-ins waiting are read ahead of the log,
            // and only for the branches that ask them (no runner, and no hold or one gone stale).
            let alive = (w.alive)();
            let held = crate::hold::standing(w.common).filter(|_| !alive);
            let fresh =
                |h: &l7r_lane::lane_hold::Hold| h.age_s((w.now)()).is_some_and(|s| s < w.hold_s);
            let waiting = w
                .waiting
                .filter(|_| !alive && !held.as_ref().is_some_and(fresh))
                .map(|asked| asked());
            // a batch too long without its fix-up is said whether the runner lives or not. `full` keeps the correctness tier's
            // lines, by which the heartbeat tells whether promotion idle was said
            let full = self.log.read();
            let all = lane_only(full);
            // A runner that stopped on an error while this wait ran is said as the wait's own line and never written, since the
            // log already holds the stop. Its own `owed` line may have been shown at a prompt, which moves the same mark, and
            // that line's `stopped` field counts as telling the death, so without this nothing more would come.
            if !alive {
                if let Some(why) = error_stops(&all).get(self.stops_told) {
                    self.stops_told += 1;
                    return Ok(Some(vec![stop_line(why)]));
                }
            }
            // A parked batch is silent by design, so neither its silence nor its wait for a fix-up is said. Two things park one:
            // the switch `validation` off, and a live runner at `run-dispatch` `runner` that met an error and lives on to
            // dispatch builders. The park's own `owed` line has told that error already.
            // PROCESS: VALIDATION_STOPS_APART.no_stall_said
            let parked = l7r_lane::validation::off(w.common) || (alive && runner_parked(&all));
            if owed_now::gave_up_or_awaiting(w, full, &all, parked)? {
                continue;
            }
            let stranded = if alive {
                // a live runner's silent batch is said at once: its bound is grace enough
                let silent = stalled(&all, (w.now)(), w.stall_s).filter(|_| !parked);
                if let Some((b, quiet)) = silent {
                    let said = stalled_line(w.common, &b, quiet);
                    owe(
                        w.common,
                        &json!({"batch": b.id, "why": STALLED, "line": said}),
                    )?;
                    continue;
                }
                None
            } else if let Some(h) = &held {
                // With the lane held, having no runner is the hold's doing, so neither a batch left open nor the hand-ins queued
                // under it are said as a death. `make lane` and the prompt name the hold, and its release starts the runner,
                // whose lines wake this wait. Only a hold gone stale over waiting work is said, once ([`held_stale`])
                let waiting = waiting.as_deref().unwrap_or_default();
                if let Some(line) = held_stale(&all, h, (w.now)(), w.hold_s, waiting) {
                    owe(
                        w.common,
                        &json!({"why": HOLD, "held_since": h.utc, "line": line}),
                    )?;
                    continue;
                }
                None
            } else {
                dead(&all)
                    .map(|b| (json!({"batch": b.id}), dead_line(&all, &b)))
                    .or_else(|| {
                        let hs = unserved(&all, waiting.as_deref()?);
                        let shas: Vec<&str> = hs.iter().map(|h| h.commit.as_str()).collect();
                        (!hs.is_empty())
                            .then(|| (json!({"unserved": shas}), unserved_line(&all, &hs)))
                    })
            };
            if let Some((mut fields, line)) = stranded {
                let first = *self.since.get_or_insert((w.now)());
                if (w.now)() - first >= w.grace_s {
                    fields["why"] = json!(DEAD);
                    fields["line"] = json!(line);
                    owe(w.common, &fields)?;
                    continue;
                }
            } else {
                self.since = None;
                // a repair no builder holds is asked ahead of the heartbeat: both may tell of the same waiting work, and the
                // repair's line names why it waits
                if let Some(p) = &w.promotion {
                    if promotion::step(w.common, p, full, (w.now)(), &mut self.asked)? {
                        continue;
                    }
                }
                // The heartbeat is asked only here, with nothing stranded, so that a line naming the cause of the stall is said
                // first and the heartbeat fills only the silence. Asked once each `promotion::ASK_S`, it is at worst a minute
                // late on an hour's limit.
                if (w.now)() - self.beat_asked >= promotion::ASK_S {
                    self.beat_asked = (w.now)();
                    if beat(w, &all, full)? {
                        continue;
                    }
                }
            }
            return Ok(None);
        }
    }
}
