//! A STOP ON A STALE SNAPSHOT (477 T511, the round arbiter's ruling `ask:lane-465-stale`): a snapshot batch's first pass refused on
//! rows naming no change of the batch - the stop `unowned.rs` keeps as the session's (a row beside naming a change of it, so 477
//! T151's wait on `develop` does not take it) - where `develop`'s tip has moved past the batch's snapshot (the snapshot an ancestor
//! of it, never it), ENDS THE BATCH as `make lane-end` would: nothing landed or ejected, its `landed` line and ONE info `owed` line
//! ([`PAST`], read by `landed.rs`'s `ended_batch`, waking no one) naming the rows and `develop`'s newer commit, and one
//! [`super::develop::REFORMED`] line - so the next step forms its changes on `develop`'s tip by itself, and a row beside is routed
//! to its change there. ONCE: the batch so re-formed (`develop::rebuilt`), stopped the same way, is the session's stop as before,
//! never ended a second time (the ruling: a second such stop wants its own `make arbiter-ask`). WHY: lane-444 (11.5 minutes in the
//! lane's log, formed 11:18:04Z, ended 11:29:35Z) and lane-465 (2026-12-13/14, 3 attempts, 43 changes held) each stopped every
//! attempt on such a row, their snapshot older than the fix on `develop`, and each waited on an arbiter ask and a hand lane-end.

use l7r_gate_land::land::branches::{self, short, DEVELOP};
use serde_json::{json, Value};

use super::super::{git, Lane};
use super::develop::{rebuilt, REFORMED};

/// The words of the end line that mark it as owing the session nothing (`landed.rs`'s `ended_batch`).
pub const PAST: &str = "its changes re-form on develop's tip by itself, once (477 T511, as the round arbiter ruled ask:lane-465-stale)";

/// THE END (the module's doc) of snapshot batch `id`, frozen at `d`, refused at attempt `n` on `rows` (attempt file `at`, the lane's
/// `lines`): its end line where `develop`'s tip is past `d` and the batch is not one re-formed already; none otherwise.
///
/// # Errors
///
/// `develop` unreadable, or the line that could not be written.
pub(in crate::runner::run) fn ended(
    l: &Lane,
    (id, d, n): (&str, &str, usize),
    rows: &[String],
    at: &str,
    lines: &[Value],
) -> Result<Option<String>, String> {
    if rebuilt(lines, id) {
        return Ok(None);
    }
    let tip = branches::tip(&l.coordinator_tree(), DEVELOP)?.unwrap_or_default();
    let past = !tip.is_empty()
        && tip != d
        && git(l.common, &["merge-base", "--is-ancestor", d, &tip]).0 == Some(0);
    if !past {
        return Ok(None);
    }
    l.append(
        REFORMED,
        &json!({"batch": id, "frozen": d, "develop": tip, "rows": rows, "attempt": at, "past": true}),
    )?;
    Ok(Some(format!(
        "lane: batch {id} (develop's snapshot {}) ended - nothing landed, nothing ejected: make land's first pass refused at attempt {n} on a row naming no change of the batch ({}), and develop has moved past its snapshot to {} - {PAST}: {at}",
        short(d),
        rows.join("; "),
        short(&tip)
    )))
}
