//! THE RUNNER MOOTS ITS OWN DUPLICATE (feature 468 T141; lane-147's r197, r198 and r199, 2026-12-03): a merge that took main found
//! red is filed as a `why` `main` integrate entry by two runners - the correctness tier's bisection (`snapshot/red.rs`, `main_red`)
//! and the lane's batch (`runner/run/snapshot/red.rs`, `main_red`) - and each snapshot after it that still holds the red files one
//! more. r197 (check-958), r198 (lane-147) and r199 (check-959) were one failing test (`rustc::tests::room`), each briefed to its own
//! builder (r198 by the session's hand, ~17 builder-minutes) and two mooted by hand.
//!
//! THE RULE: a red merge's entry just filed is answered MOOT at once - one `moot` line of the pool's log, its `duplicate_of` naming
//! the first - where an earlier red merge's entry ([`red_merge`]) is still OPEN (`builder_queue::repairs::open`); its runner then
//! starts no builder and its line owes the session nothing. ONE OPEN RED MERGE AT A TIME, a DECISION (the record silent, the easier
//! route): two reds' units are no test of one failure - the tier names `rust-changed`, the lane the test file - so any red merge
//! while one is open is read as that one's. A different failure is not lost: once the first repair is answered, the next snapshot
//! or batch still red at its merge files it anew. Asked by id order, so of two runners filing at once only the later moots itself.

use std::path::Path;

use l7r_shared::builder_queue::repairs::{self, Repair, INTEGRATE};
use serde_json::json;

/// The words a line says of a duplicate mooted here, which the lane's batch end reads as owing the session nothing.
pub const SAID: &str = "answered moot as its duplicate (468 T141): no second builder";

/// Whether a batch's end line `said` owes the session nothing: none said (the landed line's own form, 468 T129), or a red merge's
/// whose repair was mooted here as an open one's duplicate.
#[must_use]
pub fn owes_nothing(said: Option<&str>) -> bool {
    said.is_none_or(|w| w.contains(SAID))
}

/// Whether the open entry `r` is a red merge's: `why` `main`, its batch `main-<the merge>`, neither a taking's conflict (its
/// `main`) nor the lane's unmerged snapshot (its `snapshot`).
#[must_use]
pub fn red_merge(r: &Repair) -> bool {
    r.kind == INTEGRATE
        && r.why == "main"
        && r.main.is_empty()
        && r.snapshot.is_empty()
        && r.batch
            .strip_prefix("main-")
            .is_some_and(|m| !m.is_empty() && !m.contains('-'))
}

/// The number of an id `r<n>`, for the filing order.
fn number(id: &str) -> u64 {
    id.trim_start_matches('r').parse().unwrap_or(u64::MAX)
}

/// THE DUPLICATE MOOTED (the module's doc): where `repair`, just filed under `common`, is a red merge's entry and an earlier one is
/// open, the moot line written at `now` and that earlier id returned; none where `repair` stands alone (or is no red merge). An entry
/// already so answered (a resumed runner) returns the id its moot line names, writing nothing.
///
/// # Errors
///
/// The pool's log cannot be written.
pub fn same_red(common: &Path, repair: &str, now: &str) -> Result<Option<String>, String> {
    let pool = l7r_shared::lane_log::lines_of(&common.join(l7r_shared::builder_queue::LOG));
    if let Some(first) = pool.iter().find_map(|l| {
        (l["event"] == l7r_shared::lane_log::MOOT && l["repair_of"] == repair)
            .then(|| l["duplicate_of"].as_str().map(str::to_owned))
            .flatten()
    }) {
        return Ok(Some(first));
    }
    let open = repairs::open(common);
    let Some(own) = open
        .iter()
        .find(|r| r.id == repair)
        .filter(|r| red_merge(r))
    else {
        return Ok(None);
    };
    let Some(first) = open
        .iter()
        .filter(|r| red_merge(r) && number(&r.id) < number(&own.id))
        .min_by_key(|r| number(&r.id))
    else {
        return Ok(None);
    };
    let line = json!({"utc": now, "event": l7r_shared::lane_log::MOOT, "repair_of": repair, "moot": format!("the same red as {}, open and filed first: one repair a failure (468 T141)", first.id), "duplicate_of": first.id, "batch": own.batch, "units": own.units});
    super::append(common, &line).map_err(|e| e.trim_end().to_owned())?;
    Ok(Some(first.id.clone()))
}

#[cfg(test)]
mod tests;
