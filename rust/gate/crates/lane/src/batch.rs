//! THE BATCH (feature 461 T14, T101, plan D5, D14; data-model.md "A batch"): which waiting hand-ins the lane runs together, and the
//! batch's id. EVERYTHING WAITING when the gate is free, in hand-in order (FR-003's "in order"), WHATEVER ITS FEATURE (FR-004 as
//! amended 2026-11-28; the GM: "I would expect the second tier of the landing process to literally just run on everything that has
//! been completed since the last time we landed things"), cut only at the first waiting hand-in D14 holds behind an open batch and
//! at [`LANE_MAX`], a knob whose default is no limit. No hand-in lands ahead of an older one it was not batched with - but one a
//! first-pass hold left waiting, which the step puts off until `origin/main` moves or its recheck is due (461 T123,
//! `runner/run/held.rs`): it cannot land while its hold stands. Until T101 a
//! batch was one feature's, cut at another feature's hand-in, because `make land` took one `F=`: an interleaved queue landed in
//! batches of one (2026-11-28T06:17Z: 462, 461, 462 x7, 461 formed five), and `make land` now takes several features' tasks
//! (`land/src/land/groups.rs`). Label: the literal order (D5); the cut at a held hand-in the easier route.
//!
//! WHAT BOUNDS A LANDING IS THE FREEZE, NOT A SIZE (the GM 2026-11-28: "if we have other tasks completed while we are iterating on
//! fixing the set of things to land which we already began, then we probably want to complete those before pulling in the next thing.
//! because otherwise we could end up in a state where we are just landing forever ... But I don't think that that is the same as
//! needing to enforce a maximum size, because that's more about not in more things mid-landing." - his words as dictated): a batch's changes are
//! its `batch` line's, read once when it forms (D14); the runner forms none while one is open (`runner/run.rs`'s `step`), and a red
//! run, a halving and a resume each run what is left of THAT line - so a hand-in that arrives while a batch gates, halves or stands
//! stopped joins the next batch, never the open one, however large either is (pinned in `runner/run/tests/freeze.rs`).
//!
//! D14'S OPEN-BATCH HALF: a hand-in of a task that an OPEN batch already carries (an earlier hand-in of the same feature sharing a
//! task) waits until that batch ends; a batch read its changes' shas when it formed, so a later hand-in moves no open batch. Where the
//! OLDEST waiting hand-in is held, no batch forms at all, since nothing may land ahead of it. The runner forms no batch while one is
//! open anyway (it runs one at a time); the rule is here so the batch is right by its own reading, whoever forms it.
//!
//! Only `waiting` hand-ins are batched (`log::state`): a superseded one rides inside its successor's commit (D14's handout half,
//! T09), an ejected one waits on its repair, one in an open batch is that batch's, and a build half's waits on its closing half
//! (461 T90), whose hand-in supersedes it: batched alone it was refused at its tick for the section its closing half writes.

use crate::log::{self, HandIn, HandInState, World};

mod chain;
pub use chain::{carried_ahead, chained, Chained, Wait};

/// GUESS knob (`LANE_MAX`, plan D5): the most changes a batch holds. NO LIMIT by default - `usize::MAX`, which no queue reaches, so
/// [`form`]'s `take` cuts nothing and a number set here cuts as before (the GM 2026-11-28: "I'm not sure why we wouldn't just do
/// everything all at once"; "I don't know why we're not batching more, because that was originally the whole point of the two
/// tiered landing process"). It was 6 until T101, from the two-tier threshold's "about six tasks or ninety minutes"
/// (`docs/process/process-decisions.md`, "The second tier's threshold") - but that is the most that may WAIT without a gate, a trigger to
/// run one, never the most a gate may hold; and from the 63-task batch of 2026-11-27 that "took 14 attempts", whose attempts were
/// not shown to be its size's (461 spec, "Why", its causes "partly inferred: several attempts overwrote one log"): that night's 50
/// attempts were 19 refusals before a gate, 10 red gates and 3 refusals at the tick, each repaired in the coordinator's turns one
/// at a time and the whole batch run again - where a lane batch's red is placed and ejected or halved (`attribute.rs`,
/// `halve.rs`), the rest landing, and its refusals are asked at hand-in (D4). The one cost of size the research names (bors,
/// Zuul) is the halving of a red no change can be blamed for: about log2(n) more gate runs. It does bear: 8 of the lane's 12
/// attributed reds placed no change (`lane.jsonl`, read 2026-11-28 16:50Z, defects of the lane's reading among them), and the two
/// of those batches that went on to halve took 9 runs for 6 changes (461-5) and 4 for 2 (461-7). The
/// bound, were one set: the size at which an unplaced red's halving costs more gate minutes than the batches it replaced, read
/// from the `run` lines once larger batches have run. Trial 458's verdict resets it.
pub const LANE_MAX: usize = usize::MAX;
// GUESS knob (`LANE_WAIT_S` = 0, plan D5; `docs/process/audits/lane-batch-cap.md`): the wait before a batch forms - none, so no constant: the
// runner's step forms as soon as no batch is open and a hand-in waits (`runner/run.rs`), the trial's "stronger version". Mergify's
// default 30 s (CONVENTION) priced and not taken: with a gate of minutes, hand-ins gather behind a running batch anyway. A wait
// added here adds the `forming` event that shows it (`log.rs`). Trial 458's verdict resets it with `LANE_MAX`; each batch's size
// is its `batch` line's `changes` and its runs the `landed` line's `runs`, what the trial reads from `lane.jsonl`.
// The phase-3 batch's other knobs, each beside its rule: `LANE_RETRY` = 0 (D6 step 5, `halve.rs`), `LANE_IDLE_S` (`runner.rs`),
// `LANE_REPAIR_FIRST` (`l7r_shared::builder_queue::repairs::KNOB`), `hand-in-base` and the tiers' knobs (`l7r_shared::tiers`, the switch record, 461 T130).

/// Whether `h` is held behind an open batch (D14): an open batch carries a change of `h`'s feature that shares one of its tasks.
fn held(h: &HandIn, w: &World) -> bool {
    w.batches.iter().filter(|b| b.open()).any(|b| {
        b.changes.iter().any(|c| {
            w.hand_ins
                .iter()
                .any(|o| log::names(&o.commit, c) && o.commit != h.commit && o.shares(h))
        })
    })
}

/// D5's batch of `w`: every waiting hand-in in hand-in order, of any feature, up to the first one held and at most `max`; empty
/// where nothing waits or the oldest waiting is held.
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

/// The lane's batch ids' prefix (461 T101): a batch holds several features' changes, so its id is no feature's.
pub const ID: &str = "lane-";

/// The next batch id in `log`: `lane-<n>`, n one past the highest of its `lane-` batch lines (data-model.md). The one-feature ids
/// of before T101 (`461-10`) stay as the log wrote them and are no part of the count: no later id repeats one, so each batch's
/// attempt files (`attempts/<batch>-<n>.log`) stay its own.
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
