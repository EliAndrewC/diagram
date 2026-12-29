// What waits on a gate in flight is booked to the batch whose gate it is, not to the task whose run met it: the task is ready,
// and only the gate holds it up. Two such waits are found here:
//
// - A CARRY behind a running gate. Nothing may merge into a tree while its gate runs (`karo_gate_tree::lock`), so a main
//   session's `make carry` that overlaps a gate is held behind it or refused by it. A gate holds its own tree only: a
//   landing's, the `clone` of its lines; a lane run's, the lane's tree, never the clone a session carries into. So a carry is
//   the batch's where its own line names the gate's tree ([`Run::tree`]), or, where it wrote none, where it failed
//   ([`Run::failed`]): it is then read as refused by the first gate it overlaps, a GUESS. Any other carry was held by nothing
//   and stays the task's it carried. The task's own table still ends at its carry (`Batch::from`).
// - A BUILD SLOT the gate holds. Another run's `slot-wait` seconds while a gate is in flight are that batch's, as minutes and,
//   where the run blocked a task, as blocking. No log says which holder a wait queued behind, so a gate in flight is taken to
//   hold a slot (every gate compiles): a GUESS. The waits of a batch's own landing run are its own already.
//
// A gate in flight is a landing's `gate` step (each [`super::Attempt`]'s `gates`; for an attempt with neither an end line nor a
// gate line, its whole span) or a lane run ([`super::lane`]), keyed as the lane's minutes are. Where two overlap, the one that
// started first counts.
//
// A task carried that no landing names yet (its landing falls after the window, or there is none) is the second tier's from its
// carry on, under a key of its own, `second tier: <task> (carried, no landing yet)`. A task's own table ends at its carry,
// whether or not its landing has been read.

use std::collections::HashMap;

use super::super::super::events::Word;
use super::super::super::where_time::columns::{overlap, Run, SLOT_WAIT};
use super::super::held;
use super::tier::TIER;
use super::{lane, Ix, Key, World};

// The suffix of a carried task's key while no landing names it.
pub const PENDING: &str = " (carried, no landing yet)";

// A gate in flight: its start, its end, its batch's key and the tree it holds (empty where no line named it).
pub(super) type Gate<'a> = (f64, f64, Key, &'a str);

// Each gate in flight, by its start. Made once a booking: a lane run's key is looked for among every batch's tasks.
pub(super) fn in_flight<'a>(w: &World<'a>) -> Vec<Gate<'a>> {
    let mut out: Vec<Gate<'a>> = Vec::new();
    for b in w.batches {
        let k = b.key();
        for a in &b.attempts {
            out.extend(
                a.gates
                    .iter()
                    .map(|g| (g.0, g.1, k.clone(), a.tree.as_str())),
            );
        }
    }
    for r in w.lanes {
        out.push((
            r.t0,
            r.t1,
            lane::key_of(r, w.lanes, w.batches),
            r.tree.as_str(),
        ));
    }
    out.sort_by(|a, b| a.0.total_cmp(&b.0));
    out
}

// When each task was first carried into the clone, by (feature number, task), from the carries the pool's log names. Made once a
// booking: it is asked for every line that names a task no landing lists.
pub(super) fn carried_at(
    w: &World,
    run_of: &HashMap<Word, usize>,
) -> HashMap<(String, String), f64> {
    let mut out: HashMap<(String, String), f64> = HashMap::new();
    for (id, detail) in w.carried {
        let Some(&i) = run_of.get(&Word::from(id.as_str())) else {
            continue;
        };
        let t = w.runs.runs[i].t1;
        let (feature, tasks) = held::holder(detail);
        let number = feature.split('-').next().unwrap_or_default();
        for task in tasks {
            let first = out.entry((number.to_owned(), task)).or_insert(t);
            *first = first.min(t);
        }
    }
    out
}

impl Ix<'_> {
    // The batch that a main session's `make carry`, the run `i` running `makes`, was held behind: the first gate in flight it
    // overlaps that holds its tree, or, for a carry with no tree of its own that failed, the first it overlaps.
    pub(super) fn held_carry(&self, i: usize, makes: &[String]) -> Option<Key> {
        let r = &self.w.runs.runs[i];
        if !r.by.is_empty() || !makes.iter().any(|m| m == "carry") {
            return None;
        }
        self.gates
            .iter()
            .find(|(a, b, _, tree)| *a <= r.t1 && r.t0 < *b && held_by(r, tree))
            .map(|g| g.2.clone())
    }

    // The run `i`'s slot-wait seconds inside `[x, y]` that a gate in flight held, by that gate's batch: `[x, y]` is cut
    // wherever a gate starts or finishes, and each piece that lies under a gate and holds some of the wait is one entry. None
    // for a landing's own run.
    pub(super) fn slot_gated(&self, i: usize, (x, y): (f64, f64)) -> Vec<(Key, f64)> {
        let spans = self.w.runs.runs[i].split.spans(SLOT_WAIT);
        if self.tier_run[i].is_some() || overlap(spans, x, y) <= 0.0 {
            return Vec::new();
        }
        let mut cuts = vec![x, y];
        for (a, b, ..) in &self.gates {
            cuts.extend([*a, *b].into_iter().filter(|t| x < *t && *t < y));
        }
        cuts.sort_by(f64::total_cmp);
        cuts.dedup();
        let mut out: Vec<(Key, f64)> = Vec::new();
        for w in cuts.windows(2) {
            let Some((_, _, k, _)) = self
                .gates
                .iter()
                .find(|(a, b, ..)| *a <= w[0] && w[1] <= *b)
            else {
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

    // The key for a line naming `key` at `t` where no landing lists its task: the second tier's pending key from the task's
    // carry on, else none.
    pub(super) fn pending(&self, key: &Key, number: &str, t: f64) -> Option<Key> {
        if key.1 == "-" {
            return None;
        }
        let at = *self.carried_at.get(&(number.to_owned(), key.1.clone()))?;
        (at <= t).then(|| (key.0.clone(), format!("{TIER}{}{PENDING}", key.1)))
    }
}

// Whether a gate holding `tree` held the carry `r`: the carry's own line names that tree, or it named none and failed.
fn held_by(r: &Run, tree: &str) -> bool {
    if r.tree.is_empty() {
        r.failed
    } else {
        r.tree == tree
    }
}
