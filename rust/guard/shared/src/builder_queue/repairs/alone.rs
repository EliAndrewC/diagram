//! A RED ALONE BATCH'S REPAIR, AS THE QUEUE READS IT (465 T03, lane-48's f83 on 464 T163): a batch of develop's own commits with
//! no hand-in (the lane's `runner/run/snapshot/alone.rs`) that ends red - its tier review's findings, its gate's red, its push
//! refused - files ONE `integrate` entry, `why` `review`, `red` or `push`, with NO `eject` line: nothing is ejected, the commits
//! stay on develop. Rule 1 of the module's doc therefore never offered it, and the tip stood held, said hourly, for a builder
//! nobody was told to send (its tests read `repairs.jsonl` back and never asked the queue).
//!
//! WHICH ENTRY: kind `integrate`, `why` one of [`WHYS`], and its `batch` one whose `batch` line in the lane's log is `alone` - T19's
//! push that failed twice is `why` `push` too, but of a batch of hand-ins, with eject lines, and rule 1's. A `why` `main` entry of
//! an alone batch (its merge with main not clean) is `staged::main_open`'s, read before this.
//!
//! OPEN while no done (or `moot`) line answers it, and while `origin/main` as the clone last fetched it lacks the snapshot the batch
//! was formed over - a later batch that landed it (a hand-in's, which reviews and gates the whole span) leaves nothing to repair.
//!
//! ITS HOLDER, a DECISION of 465 T03 (the record silent): as a `why` `main` entry's - its id its task, `staged::MAIN_KEY` its
//! feature (`make builder-brief REPAIR=r<n>`, 477 T108): the commits are no task's, the entry's own `feature` is only
//! where the gate was filed (the first integrate repair's, else the review's home), and the `main` holder is the one that already
//! briefs with no task line, stands its tree at `staging`'s tip and hands in ONE ordinary commit there (the land crate's
//! `hand_in/integrate.rs`), which the correctness tier carries onto develop - the move the held tip waits for.
// GUARD_EDIT_OK: 465 T03 - a new operation, a red alone batch's integrate repair offered by the builders' queue

use serde_json::Value;

use super::staged::{Ancestry, MAIN_KEY};
use super::Repair;

/// The `why`s an alone batch's red files (the lane's `alone.rs`, step 4), less `main`, which `staged` reads.
pub const WHYS: [&str; 3] = ["review", "red", "push"];

/// Where the clone last fetched main: a snapshot on it has landed.
const ORIGIN_MAIN: &str = "refs/remotes/origin/main";

/// The `batch` line of the alone batch `batch` in the lane's log `lane`; none where it formed otherwise.
fn formed(lane: &[Value], batch: &str) -> Option<String> {
    lane.iter()
        .find(|l| l["event"] == "batch" && l["batch"] == batch)
        .filter(|l| l["alone"] == true)
        .map(|l| l["snapshot"].as_str().unwrap_or_default().to_owned())
}

/// Whether `e` is an alone batch's red entry (the module's doc).
pub(super) fn is(e: &Value, lane: &[Value]) -> bool {
    e["kind"] == super::INTEGRATE
        && WHYS.iter().any(|w| e["why"] == *w)
        && formed(lane, e["batch"].as_str().unwrap_or_default()).is_some()
}

/// An alone batch's red entry `e`, where it is open (the module's doc).
pub(super) fn open(
    known: &Ancestry,
    e: &Value,
    lane: &[Value],
    answered: &dyn Fn(&str) -> bool, // GUARD_EDIT_OK: feature 477 T265 - the done lines asked by repair, not passed an entry
) -> Option<Repair> {
    let id = e["repair"].as_str().filter(|i| !i.is_empty())?;
    if answered(id) {
        return None;
    }
    let batch = e["batch"].as_str().unwrap_or_default();
    let snapshot = formed(lane, batch)?;
    if known.holds(&snapshot, ORIGIN_MAIN) {
        return None;
    }
    let text = |k: &str| e[k].as_str().unwrap_or_default().to_owned();
    Some(Repair {
        id: id.to_owned(),
        key: MAIN_KEY.to_owned(),
        tasks: vec![id.to_owned()],
        kind: super::INTEGRATE.to_owned(),
        batch: batch.to_owned(),
        why: text("why"),
        units: super::strings(&e["units"]),
        attempt: text("attempt"),
        snapshot,
        ..Repair::default()
    })
}

/// The commit [`open`] asks of `origin/main` for the alone entry `e` (472 T13, [`Ancestry`]), where it asks one.
pub(super) fn ask(e: &Value, lane: &[Value]) -> Option<(&'static str, String)> {
    formed(lane, e["batch"].as_str().unwrap_or_default()).map(|s| (ORIGIN_MAIN, s))
}

/// An alone entry's reading: a red review's findings where its log holds them, a red gate's output, a push's output.
pub(super) fn read(r: &Repair) -> String {
    match r.why.as_str() {
        "review" => format!(
            "the tier review's findings in {}: {}",
            r.attempt,
            r.units.join("; ")
        ),
        "push" => format!("the push's output {}", r.attempt),
        _ => format!("the gate's output {}", r.attempt),
    }
}
