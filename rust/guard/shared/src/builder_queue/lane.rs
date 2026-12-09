//! A LANE CONDITION AS A WAIT THE TOOL CHECKS (468 T94). Found 2026-12-03: 468 T87's real hold was "a clean lane batch after r164",
//! which neither `waits=T<n>` nor `waits=session` checks, so it sat on a `waits=GM` (468 T90's finding) and then on a word only an
//! edit ended. `waits=lane:<id>` names a batch of the lane's log (`lane-114`) or a repair entry (`r164`), read as the batch its line
//! in `l7r-lane/repairs.jsonl` names (every entry carries one, 169 of 169 on 2026-12-03). The entry WAITS while that batch's state
//! ([`crate::lane_log::state_of`]) is anything but `landed` - `stopped` too, which a resume reopens - and ends ON ITS OWN when the
//! batch lands. An id the log names no such batch for (a typo, or a repair of a check-tier snapshot, `check-<n>`, which forms no
//! batch) holds NOTHING, as an unasked GM wait does: READY and flagged ([`flag`]), and `make queue-add` refuses it.
// GUARD_EDIT_OK: feature 468 T94 - a lane-condition wait the tool checks

use serde_json::Value;
use std::collections::BTreeMap;
use std::fmt::Write as _;

use crate::lane_log::{Batch, BatchState}; // GUARD_EDIT_OK: feature 477 T265 - the batches formed by the caller

use super::{Entry, Facts};

/// What a lane wait's id resolves to: the batch, and its state; none where the log names no such batch.
pub type Resolved = Option<(String, BatchState)>;

/// A lane wait's word: `lane:<id>`, the id of ASCII letters, digits and `-`.
pub(super) fn is_word(w: &str) -> bool {
    w.strip_prefix("lane:").is_some_and(|id| {
        !id.is_empty() && id.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')
    })
}

/// A line's lane waits' ids, from its `waits=` words.
pub(super) fn of(waits: &[String]) -> Vec<String> {
    waits
        .iter()
        .filter(|w| is_word(w))
        .filter_map(|w| w.strip_prefix("lane:"))
        .map(str::to_owned)
        .collect()
}

/// The entry's lane waits as its line writes them.
pub(super) fn words(e: &Entry) -> impl Iterator<Item = String> + '_ {
    e.lane.iter().map(|id| format!("lane:{id}"))
}

/// The batch `id` names - a batch of `lane` (the lane's log) by its own id, or a repair entry of `repairs` by its `batch` - and that
/// batch's state; none where the log forms no such batch.
// GUARD_EDIT_OK: feature 477 T265 - the lane's batches formed once by the caller, not again a wait
/// `batches` is the lane's log's batches, formed once by the caller ([`crate::lane_log::batches`], 477 T265).
#[must_use]
pub fn resolve(id: &str, batches: &[Batch], repairs: &[Value]) -> Resolved {
    let batch = repairs
        .iter()
        .rev()
        .find(|r| r["repair"] == id)
        .and_then(|r| r["batch"].as_str())
        .unwrap_or(id);
    let b = batches.iter().rev().find(|b| b.id == batch)?;
    Some((b.id.clone(), b.state.clone()))
}

/// [`resolve`] for each lane wait of `entries`, by its id: what [`super::board`] fills [`Facts::lane`] with. The repairs' file is
/// read, and the lane's batches formed ([`super::facts::Reads::batches`], once a ranking, 477 T265), only where an entry waits on
/// the lane.
#[must_use]
pub fn all(reads: &super::facts::Reads, entries: &[Entry]) -> BTreeMap<String, Resolved> {
    let ids: Vec<&String> = entries.iter().flat_map(|e| &e.lane).collect();
    if ids.is_empty() {
        return BTreeMap::new();
    }
    let repairs = crate::lane_log::write::repairs(&reads.common);
    let batches = reads.batches();
    ids.into_iter()
        .map(|id| (id.clone(), resolve(id, batches, &repairs)))
        .collect()
}

/// What entry `e`'s lane waits hold it on: each batch not landed, named with its state (`the lane (repair r164's batch lane-114
/// gating 2)`); nothing for one landed or one [`Facts::lane`] finds no batch for; `the lane (<id>)` where it was not read (facts
/// made by hand).
#[must_use]
pub fn waits(e: &Entry, f: &Facts) -> Vec<String> {
    let on = |id: &String| match f.lane.get(id) {
        None => Some(format!("the lane ({id})")),
        Some(None | Some((_, BatchState::Landed))) => None,
        Some(Some((b, s))) if b == id => Some(format!("the lane (batch {b} {s})")),
        Some(Some((b, s))) => Some(format!("the lane (repair {id}'s batch {b} {s})")),
    };
    e.lane.iter().filter_map(on).collect()
}

/// The flag on each lane wait of `e` that [`Facts::lane`] finds no batch for, `pad` before it; nothing otherwise.
#[must_use]
pub fn flag(e: &Entry, f: &Facts, pad: &str) -> String {
    let unknown = e.lane.iter().filter(|id| f.lane.get(*id) == Some(&None));
    unknown.fold(String::new(), |mut out, id| {
        let _ = writeln!(out, "{pad}FLAG: {} waits=lane:{id} but the lane's log names no such batch or repair, so it is READY. Name a batch (lane-<n>) or a repair (r<n>) of make lane, or drop the word", e.name());
        out
    })
}
