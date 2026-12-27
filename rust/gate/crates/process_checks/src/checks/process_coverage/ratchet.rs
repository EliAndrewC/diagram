// The ratchet on items: the ledger against its copy at the base, so that none loses its row.

use super::ledger::{by_id, Row};
use super::LEDGER;

// PROCESS: REVIEWER_NOTE_NEVER_LOST.row_never_removed
// The ratchet's problems: `now` the rows as they stand, `base` the base's.
pub(super) fn judge(now: &[Row], base: &[Row], out: &mut Vec<String>) {
    let here = by_id(now);
    for id in by_id(base).keys().filter(|id| !here.contains_key(*id)) {
        out.push(format!("{LEDGER}: {id} was a row at the base and is gone - a row is never removed: put it back (a note no longer wanted is marked overtaken, make note-mark)"));
    }
}
