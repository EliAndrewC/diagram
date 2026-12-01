//! WHOSE ARE THE WAIT-LOOP BLOCKING MINUTES (471 T03, from 451 T328). On 2026-11-26, over 17:00Z to 18:58:30Z, `wait loops (held
//! open, no work)` was 25.6 of the window's 128.7 blocking minutes, its largest category; T298 had found 12.1 min of the like inside
//! one batch to be another task's leftover: the T304 builder's measuring loop, 17:49Z to past 19:08Z, named in the coordinating
//! session's Stop `inflight` and taken as what the session's wait was on because it ended last (`each_task`), a run with no clue
//! blocking its waiter's task ([`super::tier::Blocks::Waiter`]). T298 fixed it for a batch's landing run alone.
//!
//! THE RULE: a BUILDER's wait loop (a run of the wait category whose `by` is an agent no review kind claims) blocks nothing once its
//! builder has reported - from that builder's last stop on, the piece is no candidate of any wait, so the wait it sat in is booked
//! to what else was in flight, or named as nothing in flight. Before the stop it is the builder's own wait and blocks as before (its
//! waiter's task, or its clue). Each wait-loop run that blocked a task, or would have, is LISTED ([`Loop`]): its starter, its span,
//! its builder's last stop, the seconds it blocked each task and the seconds it sat past that stop, blocking nothing - so the
//! report says which loops a task was truly held by and which were a builder's leftover shell.

use std::fmt::Write as _;

use super::super::super::events::{fixed, hhmm};
use super::{is_wait, review_cat, Cand, Ix, Key, Ledger};

/// One wait-loop run, as the booking met it.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct Loop {
    /// Who started it: a builder's or review agent's id, or `s:<sid>`, a main session's.
    pub by: String,
    /// Its span.
    pub span: (f64, f64),
    /// Its builder's last stop, where a builder started it.
    pub reported: Option<f64>,
    /// The seconds it blocked each task, in the order first booked: the waits a task was truly held by.
    pub blocked: Vec<(Key, f64)>,
    /// The seconds it was in flight in a wait after its builder had reported, blocking nothing: a leftover shell.
    pub leftover: f64,
}

impl Ix<'_> {
    /// Where the run `i` is a builder's wait loop, that builder's last stop.
    pub(super) fn loop_reported(&self, i: usize) -> Option<f64> {
        let r = &self.w.runs.runs[i];
        if r.by.is_empty() || !is_wait(&self.run_cats[i].0) {
            return None;
        }
        let a = *self.agent_of.get(r.by.as_str())?;
        let agent = &self.w.agents[a];
        (review_cat(&agent.kind).is_none() && !agent.spans.is_empty())
            .then(|| self.span(Cand::Agent(a)).1)
    }

    /// Whether `c`'s piece from `x` is a builder's leftover wait loop: its builder has reported.
    pub(super) fn leftover(&self, c: Cand, x: f64) -> bool {
        matches!(c, Cand::Run(i) if self.loop_reported(i).is_some_and(|end| x >= end))
    }

    /// The run `i`'s listing, made at its first booking.
    fn loop_row<'l>(&self, l: &'l mut Ledger, i: usize) -> &'l mut Loop {
        let r = &self.w.runs.runs[i];
        l.loops.entry(r.id.clone()).or_insert_with(|| Loop {
            by: if r.by.is_empty() {
                format!("s:{}", r.sid)
            } else {
                r.by.clone()
            },
            span: (r.t0, r.t1),
            reported: self.loop_reported(i),
            ..Loop::default()
        })
    }

    /// `secs` of the wait-loop run `i` booked blocking `to` (none: a wait held by it that blocked no task, not listed).
    pub(super) fn note_blocked(&self, l: &mut Ledger, i: usize, to: Option<&Key>, secs: f64) {
        let Some(k) = to else {
            return;
        };
        let row = self.loop_row(l, i);
        match row.blocked.iter_mut().find(|(x, _)| x == k) {
            Some(e) => e.1 += secs,
            None => row.blocked.push((k.clone(), secs)),
        }
    }

    /// `secs` of the wait-loop run `i` in flight in a wait after its builder reported, blocking nothing.
    pub(super) fn note_leftover(&self, l: &mut Ledger, i: usize, secs: f64) {
        self.loop_row(l, i).leftover += secs;
    }
}

/// The section: each wait-loop run that blocked a task or sat in a wait past its builder's report, by its start.
pub fn table(out: &mut String, l: &Ledger) {
    out.push_str(
        "## Wait loops: what each blocked, and which were a builder's leftover (471 T03)\n\n",
    );
    let mut rows: Vec<(&String, &Loop)> = l
        .loops
        .iter()
        .filter(|(_, r)| !r.blocked.is_empty() || r.leftover > 0.0)
        .collect();
    if rows.is_empty() {
        out.push_str("No wait loop blocked a task or sat in a wait past its builder's report.\n\n");
        return;
    }
    rows.sort_by(|a, b| a.1.span.0.total_cmp(&b.1.span.0).then(a.0.cmp(b.0)));
    out.push_str(
        "A wait loop blocks what it waits on (its waiter's task, or its clue) - a wait the task was truly HELD by - until its builder \
         reports: from the builder's last stop it blocks nothing (a LEFTOVER shell), and the wait it sat in is booked to what else was \
         in flight. Minutes are of the window.\n\n\
         | run | started by | span | builder reported | blocked (min) | leftover min | reading |\n\
         |---|---|---|---|---|---|---|\n",
    );
    for (id, r) in rows {
        let blocked: Vec<String> = r
            .blocked
            .iter()
            .map(|(k, s)| format!("{} {} {}", k.0, k.1, fixed(s / 60.0, 1)))
            .collect();
        let reading = match (r.blocked.is_empty(), r.leftover > 0.0) {
            (false, false) => "held",
            (true, _) => "leftover",
            (false, true) => "held, then leftover",
        };
        let _ = writeln!(
            out,
            "| {id} | {} | {}-{} | {} | {} | {} | {reading} |",
            r.by,
            hhmm(r.span.0),
            hhmm(r.span.1),
            r.reported.map_or_else(|| "-".to_owned(), hhmm),
            if blocked.is_empty() {
                "-".to_owned()
            } else {
                blocked.join("; ")
            },
            fixed(r.leftover / 60.0, 1)
        );
    }
    out.push('\n');
}
