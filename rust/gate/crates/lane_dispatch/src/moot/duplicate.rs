// THE RUNNER MOOTS ITS OWN DUPLICATE. A merge that took main and was found red is filed as a `why` `main` integrate entry by two
// runners, the correctness tier's bisection (`lane_tier/src/snapshot/red.rs`, `main_red`) and the lane's batch
// (`lane_snapshot/src/run/snapshot/red.rs`, `main_red`), and each later snapshot in which the red still stands adds one entry more. So
// one failing test would be briefed to several builders at once.
//
// THE RULE: a red merge's entry just filed is answered moot at once where an earlier red merge's entry ([`red_merge`]) is still open
// (`builder_queue::repairs::open`): one `moot` line of the pool's log, its `duplicate_of` naming the first. Its runner then starts no
// builder and its line owes the session nothing.
//
// Any red merge filed while one is open is read as that one's, since the two cannot be compared: the tier names `rust-changed` where
// the lane names the test file. A different failure is not lost, because once the first repair is answered the next snapshot or batch
// still red at its merge files it anew. The order asked is that of the ids, so of two runners filing at once only the later moots
// its own.

use std::path::Path;

use karo_queue::builder_queue::repairs::{self, Repair, INTEGRATE};
use serde_json::json;

// The words a line says of a duplicate mooted here, which the lane's batch end reads as owing the session nothing.
pub const SAID: &str = "answered moot as its duplicate (468 T141): no second builder";

// Whether a batch's end line `said` owes the session nothing: either it names no repair (`said` is none), or its repair is a red
// merge's that was mooted here as an open one's duplicate.
#[must_use]
pub fn owes_nothing(said: Option<&str>) -> bool {
    said.is_none_or(|w| w.contains(SAID))
}

// Whether the open entry `r` is a red merge's: `why` `main`, its batch `main-<the merge>`, neither a taking's conflict (its
// `main`) nor the lane's unmerged snapshot (its `snapshot`).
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

// The number of an id `r<n>`, for the filing order.
fn number(id: &str) -> u64 {
    id.trim_start_matches('r').parse().unwrap_or(u64::MAX)
}

// PROCESS: REPAIR_CLOSED_WITHOUT_BUILD.same_red_kept_once
// THE DUPLICATE MOOTED: where `repair`, just filed under `common`, is a red merge's entry and an earlier one is open, the moot line is
// written at `now` and that earlier id returned. None where `repair` stands alone or is no red merge. An entry already so answered (a
// resumed runner) returns the id its moot line names, and nothing is written.
//
// # Errors
//
// The pool's log cannot be written.
pub fn same_red(common: &Path, repair: &str, now: &str) -> Result<Option<String>, String> {
    let pool = crate::log::pool(common);
    if let Some(first) = pool.iter().find_map(|l| {
        (l["event"] == karo_lane::lane_log::MOOT && l["repair_of"] == repair)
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
    let line = json!({"utc": now, "event": karo_lane::lane_log::MOOT, "repair_of": repair, "moot": format!("the same red as {}, open and filed first: one repair a failure (468 T141)", first.id), "duplicate_of": first.id, "batch": own.batch, "units": own.units});
    super::append(common, &line).map_err(|e| e.trim_end().to_owned())?;
    Ok(Some(first.id.clone()))
}

#[cfg(test)]
mod tests;
