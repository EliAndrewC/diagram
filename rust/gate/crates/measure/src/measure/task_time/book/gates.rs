//! A GATE IN FLIGHT, WAITED ON (feature 471 T02, from 451 T319). T298's task line names three signals that something has begun to
//! wait on the second tier - "a carry behind a running gate, a repair, a build slot" (the coordinating session's words of 2026-11-26,
//! relaying the GM's third message in request.md's T298 section). T298 booked a repair, a gate waited on alone and a foreground gate
//! to the batch; the other two were booked to the task whose run met them. Booked here to the batch whose gate was in flight:
//!
//! - A CARRY behind a running gate: a main session's `make carry` whose run overlaps a gate in flight - held behind it or refused by
//!   it, since nothing may merge into a tree while its gate runs (`l7r_gate_tree::lock`, feature 385 T30) - is that batch's, its
//!   minutes and what it blocks. The run says neither "held" nor "refused" (a run keeps no exit code), so any overlap is read as one:
//!   a GUESS. The task's own table still ends at its carry (`Batch::from`).
//! - A BUILD SLOT the gate holds: another run's `slot-wait` seconds spent while a gate is in flight are that batch's, minutes and,
//!   where the run blocked a task, blocking. Which holder the wait queued behind is logged nowhere, so a gate in flight is read as
//!   holding a slot (every gate compiles): a GUESS. A batch's own landing run's waits are its own already.
//!
//! A GATE IN FLIGHT is a landing's `gate` step (each [`super::Attempt`]'s `gates`; an attempt in flight with no gate line yet, its
//! whole span) or a lane run ([`super::lane`]), keyed as the lane's minutes are; where two overlap, the one that started first.
//!
//! AND A TASK CARRIED that no landing names yet (its landing after the window, or none): its time from its carry on is the second
//! tier's, under a key of its own, `second tier: <task> (carried, no landing yet)` - "a task's own table ends at its carry into the
//! clone" (T298's line) whether or not its landing is read. Before this it stayed in its own table until a landing named it.

use super::super::super::where_time::columns::{overlap, SLOT_WAIT};
use super::super::held;
use super::tier::TIER;
use super::{lane, Ix, Key};

/// The suffix of a carried task's key while no landing names it.
pub const PENDING: &str = " (carried, no landing yet)";

impl Ix<'_> {
    /// Each gate in flight (the module's doc): its span and its batch's key.
    pub(super) fn gates(&self) -> Vec<(f64, f64, Key)> {
        let mut out: Vec<(f64, f64, Key)> = Vec::new();
        for b in self.w.batches {
            let k = b.key();
            for a in &b.attempts {
                out.extend(a.gates.iter().map(|g| (g.0, g.1, k.clone())));
            }
        }
        for r in self.w.lanes {
            out.push((r.t0, r.t1, lane::key_of(r, self.w.lanes, self.w.batches)));
        }
        out.sort_by(|a, b| a.0.total_cmp(&b.0));
        out
    }

    /// The batch a main session's `make carry`, the run `i` running `makes`, was held behind: the first gate in flight it overlaps.
    pub(super) fn held_carry(&self, i: usize, makes: &[String]) -> Option<Key> {
        let r = &self.w.runs.runs[i];
        if !r.by.is_empty() || !makes.iter().any(|m| m == "carry") {
            return None;
        }
        self.gates()
            .into_iter()
            .find(|(a, b, _)| *a <= r.t1 && r.t0 < *b)
            .map(|g| g.2)
    }

    /// The run `i`'s slot-wait seconds inside `[x, y]` that a gate in flight held, by that gate's batch, a piece a
    /// line; none for a landing's own run.
    pub(super) fn slot_gated(&self, i: usize, (x, y): (f64, f64)) -> Vec<(Key, f64)> {
        let spans = self.w.runs.runs[i].split.spans(SLOT_WAIT);
        if self.tier_run[i].is_some() || overlap(spans, x, y) <= 0.0 {
            return Vec::new();
        }
        let gates = self.gates();
        let mut cuts = vec![x, y];
        for (a, b, _) in &gates {
            cuts.extend([*a, *b].into_iter().filter(|t| x < *t && *t < y));
        }
        cuts.sort_by(f64::total_cmp);
        cuts.dedup();
        let mut out: Vec<(Key, f64)> = Vec::new();
        for w in cuts.windows(2) {
            let Some((_, _, k)) = gates.iter().find(|(a, b, _)| *a <= w[0] && w[1] <= *b) else {
                continue;
            };
            let secs = overlap(spans, w[0], w[1]);
            if secs <= 0.0 {
                continue;
            }
            out.push((k.clone(), secs));
        }
        out
    }

    /// Where `task` of the feature numbered `number` was first carried into the clone, by a carry the pool's log names.
    pub(super) fn carried_at(&self, number: &str, task: &str) -> Option<f64> {
        self.w
            .carried
            .iter()
            .filter(|(_, detail)| {
                let (f, tasks) = held::holder(detail);
                f.split('-').next() == Some(number) && tasks.iter().any(|t| t == task)
            })
            .filter_map(|(id, _)| self.run_of.get(id.as_str()))
            .map(|&i| self.w.runs.runs[i].t1)
            .reduce(f64::min)
    }

    /// The key a line naming `key` at `t` is booked to where no landing lists its task: the second tier's pending key from its carry
    /// on, else none (the module's doc).
    pub(super) fn pending(&self, key: &Key, number: &str, t: f64) -> Option<Key> {
        let at = self.carried_at(number, &key.1)?;
        (at <= t && key.1 != "-").then(|| (key.0.clone(), format!("{TIER}{}{PENDING}", key.1)))
    }
}
