// 477 T312: the reversal rows of builders that ended without their own hand-in, swept at any builder's.

// GUARD_EDIT_OK: feature 477 T312 - an ended builder's reversal rows swept; they hold only its own dispatches, which have ended

use std::path::Path;

use serde_json::{Map, Value};

use crate::checks::{text, with_owed};

// How long a builder's reversal row stands with no sign its author lives before any builder's hand-in sweeps it (a GUESS knob, 477
// T312): 6 hours past both the row's own time and its author's last transcript write. A live builder writes its transcript at
// every tool call, its longest quiet spell a foreground call (600 s at most, `builder_confine_hooks/background.rs`) or a review
// agent it waits on; the 43 rows 477 T286 removed by hand were 21 to 396 hours idle (2026-12-09).
// PROCESS: ROUND_ARBITER_RULES_AT_TRIPWIRE.reversal_tripped
pub const ENDED_S: f64 = 6.0 * 3600.0;

// Removes, under the owed lock, every builder's reversal row (`by` set) whose author shows no life at `now` (477 T312): neither the
// row (its `t`, none read as the epoch) nor the author's newest transcript under `projects` ([`l7r_records::ledger::cost::transcript`],
// none read as never) written within [`ENDED_S`]. Such a row holds only its builder's dispatches (`holds_who`), and a builder that
// ended without its own `make builder-done` ([`super::sweep_own`]) makes no more. A `projects` that is no directory judges no one
// ended, and the session's own rows (no `by`) and every other kind stay. Writes only where a row went.
//
// # Errors
//
// The lock or the file cannot be had.
pub fn sweep_ended(common: &Path, projects: &Path, now: f64) -> Result<(), String> {
    let looked = projects.is_dir();
    let written = |by: &str| {
        l7r_records::ledger::cost::transcript(by, projects)
            .and_then(|p| std::fs::metadata(p).ok())
            .map_or(0.0, |m| l7r_records::ledger::cost::py_mtime(&m))
    };
    let ended = |v: &Value| {
        let by = text(v, "by");
        looked
            && !by.is_empty()
            && text(v, "kind") == "reversal"
            && now - v.get("t").and_then(Value::as_f64).unwrap_or(0.0) > ENDED_S
            && now - written(by) > ENDED_S
    };
    with_owed(common, &mut |state| {
        let before = state.as_object().map_or(0, Map::len);
        if let Some(map) = state.as_object_mut() {
            map.retain(|_, v| !ended(v));
        }
        state.as_object().map_or(0, Map::len) != before
    })
}
