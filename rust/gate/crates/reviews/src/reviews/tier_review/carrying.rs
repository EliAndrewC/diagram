//! A CARRIED FINDING IS NEVER RED WHILE IT IS FILED (468 T180; lane-178, 2026-12-05): a batch review's finding of a class
//! [`CARRIED`](super::CARRIED) names is written with `"carrying": true` on its own `finding` line, in the same append as the reply,
//! and [`super::state`] reads it answered from that line on - its `deferred` or `folded` line, written once the lane's record has
//! filed it, answering it after. Where the carry fails (the filing, the deferral or the fold), the record writes an `uncarried` line
//! ([`uncarry`]) and the finding is red again, the fix-in-place route as before.
//!
//! WHY on the finding's own line: the lane's record wrote the finding first, then ran `make task-add` (seconds), and only then its
//! `deferred` line; the runner's poll between the two read f245 red and appended `review f245 edge` to the batch's fix-up r236,
//! which mended it, so its task 468 T179 was briefed and withdrawn as already built (0f1e7ca2b8). A mark written with the finding
//! leaves no window. A DECISION: a record killed between the two leaves the finding answered with no task - its record's printed
//! lines say so - where before it stayed red; a killed record is the rarer case and its output names what it filed.

use std::path::Path;

use serde_json::{json, Value};

/// The `finding` line's field marking it carried at its record.
pub const FIELD: &str = "carrying";

/// Each `finding` line of `lines` of a class [`CARRIED`](super::CARRIED) names marked [`FIELD`].
pub(super) fn mark(lines: &mut [Value]) {
    for l in lines.iter_mut().filter(|l| l["event"] == "finding") {
        let carried = l["class"]
            .as_str()
            .and_then(super::Class::of)
            .is_some_and(|c| super::CARRIED.contains(&c));
        if carried {
            l[FIELD] = json!(true);
        }
    }
}

/// The findings of one batch's lines `own` marked [`FIELD`] that no `uncarried` line names: answered by their carry.
pub(super) fn held<'a>(own: &[&'a Value]) -> Vec<&'a Value> {
    let uncarried = |id: &Value| {
        own.iter()
            .any(|l| l["event"] == "uncarried" && l["id"] == *id)
    };
    own.iter()
        .filter(|l| l["event"] == "finding" && l[FIELD] == true && !uncarried(&l["id"]))
        .map(|l| &l["id"])
        .collect()
}

/// Batch `batch`'s finding `id` UNCARRIED: its carry failed, so it is red again (the module's doc). One line, where none says so yet.
///
/// # Errors
///
/// The log that cannot be written.
pub fn uncarry(common: &Path, now: &str, batch: &str, id: &str) -> Result<(), String> {
    let log = super::read(common);
    let said = |l: &Value| l["event"] == "uncarried" && l["batch"] == batch && l["id"] == id;
    if log.iter().any(said) {
        return Ok(());
    }
    super::append(
        common,
        &[json!({"utc": now, "event": "uncarried", "batch": batch, "id": id})],
    )
}
