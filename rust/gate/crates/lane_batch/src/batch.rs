// Which waiting hand-ins the lane runs together, and the batch's id. A batch is everything that waits when the gate is free, in
// hand-in order and whatever its feature, so that one gate and one push serve all of it. It is cut only at the first waiting
// hand-in that is held behind an open batch ([`held`]) and at [`LANE_MAX`], which by default is no limit.
//
// No hand-in lands ahead of an older one it was not batched with, except past one that a first-pass hold left waiting: that one
// cannot land while its hold stands, and the step puts it off (`run/held.rs`).
//
// What bounds a landing is that a batch is frozen, not a size. Its changes are those of its `batch` line, read once when it forms.
// The runner forms none while one is open, and a red run, a halving and a resume each run what is left of that line. So a hand-in
// that arrives meanwhile joins the next batch, however large either is. Were it let in, a batch could go on taking in new work and
// never land. (Pinned in `rust/gate/crates/lane_snapshot/src/run/form/tests.rs`.)
//
// A hand-in of a task that an open batch already carries waits until that batch ends. Where the oldest waiting hand-in is held, no
// batch forms at all, since nothing may land ahead of it. The rule stands here, though the runner forms no batch while one is open,
// so that a batch is right by its own reading, whoever forms it.
//
// Only `waiting` hand-ins are batched (`log::states`). A superseded one rides in its successor's commit, an ejected one waits on
// its repair, and one in an open batch is that batch's. A build half's is batched as any other: its message leaves its task open, so
// nothing asks for the plan section its closing half writes.

use crate::log::{self, HandIn, HandInState, World};

mod chain;
pub use chain::{carried_ahead, chained, Chained, Wait};

// GUESS knob (`LANE_MAX`): the most changes a batch holds. By default there is no limit - `usize::MAX`, which no queue reaches -
// because a larger batch gets more work out of one gate. The one cost of size is the halving of a red that no change can be blamed
// for, about log2(n) more gate runs. A bound, if one is ever set, belongs at the size where that halving costs more gate minutes
// than the batches it replaced, read from the `run` lines (`docs/process/audits/lane-batch-cap.md`).
pub const LANE_MAX: usize = usize::MAX;
// GUESS knob (`LANE_WAIT_S`; `docs/process/audits/lane-batch-cap.md`): the wait before a batch forms. It is none, and so no
// constant: the runner's step forms a batch as soon as none is open and a hand-in waits, because with a gate of minutes the
// hand-ins gather behind a running batch anyway. A wait added here would need a `forming` event to show it (`log.rs`).

// Whether `h` is held behind an open batch: one that carries another hand-in of `h`'s feature sharing one of its tasks.
fn held(h: &HandIn, w: &World) -> bool {
    w.batches.iter().filter(|b| b.open()).any(|b| {
        b.changes.iter().any(|c| {
            w.hand_ins
                .iter()
                .any(|o| log::names(&o.commit, c) && o.commit != h.commit && o.shares(h))
        })
    })
}

// The batch of `w`: every waiting hand-in in hand-in order, of any feature, up to the first one held and at most `max`. Empty where
// nothing waits or the oldest waiting is held.
#[must_use]
pub fn form<'a>(w: &World<'a>, max: usize) -> Vec<&'a HandIn> {
    w.hand_ins
        .iter()
        .zip(log::states(w))
        .filter(|(_, s)| *s == HandInState::Waiting)
        .map(|(h, _)| h)
        .take_while(|h| !held(h, w))
        .take(max)
        .collect()
}

// The prefix of a batch's id. A batch holds several features' changes, so its id names no feature.
pub const ID: &str = "lane-";

// The next batch id in `log`: `lane-<n>`, n one past the highest of its `lane-` batch lines. The older ids that name a feature
// (`461-10`) are not counted. No later id repeats one, so each batch's attempt files (`attempts/<batch>-<n>.log`) stay its own.
#[must_use]
pub fn next_id(log: &[serde_json::Value]) -> String {
    let n = log
        .iter()
        .filter(|l| l["event"] == "batch")
        .filter_map(|l| l["batch"].as_str()?.strip_prefix(ID)?.parse::<u64>().ok())
        .max()
        .unwrap_or(0);
    format!("{ID}{}", n + 1)
}

#[cfg(test)]
mod tests;
