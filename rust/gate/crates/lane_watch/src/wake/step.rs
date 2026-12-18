// PROCESS: `COORDINATOR_KEPT_AWAKE.lane_wait_running`
// PROCESS: `COORDINATOR_KEPT_AWAKE.watchdog_idle_wake`
//
// ONE POLL OF THE WAIT (477 T548): `make lane-wait`'s loop body, cut out of [`super::wait`] so the coordinator watchdog
// (`crate::watchdog`) steps the same wait once a poll - the lines the wait writes (a dead runner's, a stall's, the heartbeat, a
// hold gone stale, the promotion's) written and the wakes it gives (the lane's owed lines, an owed item come due, a handout
// served again, a pick offered, the lane drained) given by the one process a session runs. WHY: two wake-ups, `make lane-wait`
// and `make watchdog`, fired for the same lane line and were restarted apart, and on 2026-12-15 the pool-idle Stop trusted a
// lane-wait's record whose process was gone (477 T543's bgd1vetek), the session's wake down unnoticed.

use std::collections::BTreeSet;

use l7r_shared::base_refused::{self, Refused};
use l7r_shared::lane_wake::{owes, take_unread_split, wake_lines};
use l7r_shared::owed_due;
use serde_json::json;

use super::{
    beat, dead, dead_line, drained, error_stops, held_stale, outside, owe, owed_now, promotion,
    quiet, secs, settling, stalled, stalled_line, unread_owed, unserved, unserved_line, Wait, DEAD,
    HOLD, STALLED,
};
use crate::log;
use crate::offer;
use crate::tier::lane_only;

// The opening of the line a runner's error stop is said by ([`stop_line`]).
const STOP_HEAD: &str = "lane: the runner stopped (error: ";
// The close of the line a runner's error stop is said by ([`stop_line`]).
const STOP_TAIL: &str = ") - make lane shows the lane's state; make lane-start resumes it";

// The line the wait says a runner's error stop by, `why` its `stop` line's (`error: ...`).
#[must_use]
pub fn stop_line(why: &str) -> String {
    format!("lane: the runner stopped ({why}{STOP_TAIL}")
}

// The line a runner's error stop restates, where `line` is said by [`stop_line`] (477 T570): a runner stopped on its own `owed`
// line (`lane_batch/src/run/attempt.rs`'s `stopped`) stops with that line as its error, so the stop says it again.
#[must_use]
pub fn restated(line: &str) -> Option<&str> {
    line.strip_prefix(STOP_HEAD)?.strip_suffix(STOP_TAIL)
}

// What a wait carries from one poll to the next, as it started.
pub struct Waiter {
    // When the runner was first seen gone over a batch it stranded; reset whenever it is seen again or nothing is stranded.
    since: Option<f64>,
    // The runner's error stops as the wait started (464 T67).
    stops_before: usize,
    // The owed items due as the wait started, which the session has seen (470 T114).
    due_before: BTreeSet<usize>,
    // A handout refusal standing (470 T114).
    refused: Option<Refused>,
    // The pick offered as the wait started (468 T184).
    seen: offer::Seen,
    // The lane idle as the wait started (468 T275).
    drain: drained::Seen,
    // When the open repairs were last asked (477 T104; never yet).
    asked: f64,
    // When the heartbeat was last asked (477 T744; never yet): its stall read once each `promotion::ASK_S`, no longer gated by
    // main's cheap two-spawn reading.
    beat_asked: f64,
}

impl Waiter {
    // The wait's state as it starts over `w`.
    #[must_use]
    pub fn start(w: &Wait) -> Self {
        Self {
            since: None,
            stops_before: error_stops(&lane_only(&log::read(w.common))).len(),
            due_before: owed_due::due_open(w.common, secs((w.now)()))
                .into_iter()
                .map(|(id, _)| id)
                .collect(),
            refused: base_refused::standing(w.common),
            seen: offer::Seen::start(w.offer.as_ref()),
            drain: drained::Seen::start(w.drained),
            asked: f64::MIN,
            beat_asked: f64::MIN,
        }
    }

    // One poll: the lines that wake the session, where it wakes; none where the wait sleeps till the next poll. A line it writes
    // is read again at once, as the wait's loop did.
    //
    // # Errors
    //
    // A line of the lane's log that could not be written.
    pub fn step(&mut self, w: &Wait) -> Result<Option<Vec<String>>, String> {
        loop {
            // appended-red wakes alone, the oldest younger than the window, are held for another to join them (468 T45); lines that
            // owe nothing wait past the mark for one that owes an action, summed up before it (468 T129, `INFO`)
            // 477 T446: a quiet wait ends only on a line owed the session, the list's landing or a stall nothing alive works
            // (`quiet`); the rest stay past the mark, printed ahead of the line that wakes it
            let quiet_owes = || {
                w.quiet
                    .as_ref()
                    .is_none_or(|q| quiet::owes(&unread_owed(w.common), q))
            };
            if !settling(w.common, (w.now)(), w.settle_s) && owes(w.common) && quiet_owes() {
                let taken = take_unread_split(w.common);
                // the prompt's reader may have taken the owing line between the two reads: nothing owed is no wake
                if taken.iter().any(|(_, info)| !info) {
                    return Ok(Some(wake_lines(taken)));
                }
            }
            // 470 T114: what wakes the session from outside the lane's log - an owed item come due, a handout served again
            let outside = outside(
                w,
                &self.due_before,
                &mut self.refused,
                &mut self.seen,
                &self.drain,
            );
            if !outside.is_empty() {
                let mut lines = wake_lines(take_unread_split(w.common));
                lines.extend(outside);
                return Ok(Some(lines));
            }
            // a batch awaiting its fix-up past its own bound: said once, the runner alive or ended (461 T120)
            // 477 T104: the log whole, the correctness tier's lines kept, for the tier's freeze
            let full = log::read(w.common);
            let all = lane_only(&full);
            // THE RUNNER STOPPED ON AN ERROR WHILE THIS WAIT RAN (464 T67): its own `owed` line may have been shown first at a prompt,
            // which moves the same mark, and its `stopped` field tells the death, so nothing else would come - lane-24's runner stopped
            // at 21:45Z on 2026-11-29 and the wait blocked on. Said as the wait's own line, never written: the log already holds the stop
            // the lock asked once a poll, as every branch below reads it
            let alive = (w.alive)();
            if !alive {
                if let Some(why) = error_stops(&all).get(self.stops_before) {
                    return Ok(Some(vec![stop_line(why)]));
                }
            }
            // 489 T23: the switch `validation` off parks an open batch (489 T08), its silence by design - lane-571, parked, woke the
            // session as stalled - so neither its silence nor its fix-up's wait is said while it stands
            let parked = l7r_shared::validation::off(w.common);
            if owed_now::gave_up_or_awaiting(w, &full, &all, parked)? {
                continue;
            }
            let stranded = if alive {
                // a live runner's batch silent past the bound: said at once, no grace - the bound is the grace (461 T107)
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
            } else if let Some(h) = crate::hold::standing(w.common) {
                // A HELD LANE IS A STATED STATE (461 T152): no runner is the hold's doing, so neither a batch it left open nor the
                // hand-ins queued under it are said as a death; `make lane` and the prompt name the hold, and its release starts the
                // runner, whose lines wake this wait. A hold gone STALE over waiting work is said once ([`held_stale`]): the log and
                // the hand-ins are read only past the bound
                if h.age_s((w.now)()).is_none_or(|s| s >= w.hold_s) {
                    let lane = lane_only(&log::read(w.common));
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
                // 477 T104: the correctness tier frozen, else a repair no builder holds, past their own bounds - asked ahead of
                // the heartbeat since 477 T744, whose stall now holds `staging`'s lead too: the frozen line names why the tier stands
                if let Some(p) = &w.promotion {
                    if promotion::step(w.common, p, &full, (w.now)(), &mut self.asked)? {
                        continue;
                    }
                }
                // THE HEARTBEAT (464 T160; 477 T744): the lane's work kept from `develop` past its ceiling, said once a ceiling -
                // asked only here, with nothing stranded, so a death or unserved line that names the stall's cause is said first,
                // after its grace, and the heartbeat fills only the silence (464 T169, lane-45's f79); asked at most once each
                // `promotion::ASK_S`, a minute late at worst on an hour's ceiling
                if (w.now)() - self.beat_asked >= promotion::ASK_S {
                    self.beat_asked = (w.now)();
                    if beat(w, &all, &full)? {
                        continue;
                    }
                }
            }
            return Ok(None);
        }
    }
}
