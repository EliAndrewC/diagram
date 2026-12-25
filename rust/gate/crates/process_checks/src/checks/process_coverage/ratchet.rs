// The ratchet on items: the ledger against its copy at the base, so that no item loses its coverage without a reason, and none
// loses its row.
//
// - An item `COVERED` or `DECLINED` there and `UNCOVERED` here carries one more `returns` entry than it did there.
// - A row new since the base enters `UNCOVERED`. Only a split's child may enter with another status; an `UNCOVERED` child of a
//   passage `COVERED` or `DECLINED` at the base needs the passage's `split_ruling`, one that holds, or a `returns` entry of its
//   own.
// - A row is never removed, and a return once recorded is never taken out.

use std::collections::BTreeMap;

use serde_json::Value;

use super::ledger::{by_id, ruling_fault, Row};
use super::LEDGER;

fn held(status: &str) -> bool {
    matches!(status, "COVERED" | "DECLINED")
}

// PROCESS: REVIEWER_NOTE_NEVER_LOST.coverage_lost_with_reason
// PROCESS: REVIEWER_NOTE_NEVER_LOST.row_never_removed
// The ratchet's problems: `now` the rows as they stand, `base` the base's.
pub(super) fn judge(
    now: &[Row],
    base: &[Row],
    rulings: &BTreeMap<String, Value>,
    out: &mut Vec<String>,
) {
    let here = by_id(now);
    let there = by_id(base);
    for (id, b) in &there {
        let Some(r) = here.get(id) else {
            out.push(format!("{LEDGER}: {id} was a row at the base and is gone - a row is never removed: put it back (an item no longer wanted is DECLINED with its reason)"));
            continue;
        };
        let at = format!("{LEDGER}:{}: {id}", r.line);
        if r.returns() < b.returns() {
            out.push(format!("{at} had {} returns at the base and has {} - a return once recorded is never taken out: put it back", b.returns(), r.returns()));
        } else if held(b.status()) && r.status() == "UNCOVERED" && r.returns() == b.returns() {
            out.push(format!("{at} was {} at the base and is UNCOVERED with no new return - append {{\"date\": \"YYYY-MM-DD\", \"reason\": \"<why its coverage is lost>\"}} to its returns, or keep its status", b.status()));
        }
    }
    for r in now.iter().filter(|r| !there.contains_key(r.id.as_str())) {
        let at = format!("{LEDGER}:{}: {}", r.line, r.id);
        let Some(parent) = r.v.get("split_from").and_then(Value::as_str) else {
            if r.status() != "UNCOVERED" {
                out.push(format!("{at} is new since the base and {} - a new item enters UNCOVERED (only a split's child enters with another status)", r.status()));
            }
            continue;
        };
        let was = there.get(parent).map(|p| p.status()).unwrap_or_default();
        if r.status() != "UNCOVERED" || !held(was) || r.returned_with_reason() {
            continue;
        }
        let ruled = here
            .get(parent)
            .filter(|p| p.v.contains_key("split_ruling"))
            .is_some_and(|p| ruling_fault(p, &here, rulings).is_none());
        if !ruled {
            out.push(format!("{at} is an UNCOVERED split child of {parent}, which was {was} at the base, with no reason on record - name on {parent} the split_ruling whose PARTIAL holds this child's anchor among its concerns, or give {} a returns entry with its reason", r.id));
        }
    }
}
