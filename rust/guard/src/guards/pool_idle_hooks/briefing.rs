// PROCESS: `POOL_TREES_KEPT_BUSY.brief_is_handout`
//! A BRIEF STILL RUNNING IS THE HANDOUT (477 T253): `make builder-brief` takes the pick's tree only when it gets there, and a brief
//! takes minutes when the gate tool rebuilds - so the pool rule, reading the tree still free and the pick still READY, held every Stop
//! over the brief it had asked for. A `make builder-brief` of the clone (or the `l7r-gate builder-brief` it runs) in `/proc`, or a
//! Bash call of this session's transcript running one whose background task has no notice yet (`launched::briefing`: `/proc` is
//! read a moment after a make that ended, its notice on its way, as 470 T33 found for the lane-wait), counts as the handout.
// GUARD_EDIT_OK: feature 477 T253 - fixing a guard that fires on correct work: a running brief read as no handout

use std::path::Path;

use serde_json::Value;

use super::{launched, process};
use crate::shared::state::field;

/// The running brief of `clone` the Stop `input` reads, `/proc` at `proc`: `pid <n>` of the lowest such process, else
/// `background task <id>` of the newest such call of the transcript with no notice yet; none where no brief runs.
pub(crate) fn running(input: &Value, clone: &Path, proc: &Path) -> Option<String> {
    let pid = process(proc, clone, &|argv| {
        launched::brief_make(argv) || gate_brief(argv)
    });
    pid.map(|p| format!("pid {p}")).or_else(|| {
        let transcript = Path::new(field(input, "transcript_path"));
        launched::briefing(transcript, clone, proc).map(|t| format!("background task {t}"))
    })
}

/// Whether `argv` is the gate tool's `l7r-gate builder-brief`, which the make's recipe runs.
fn gate_brief(argv: &[String]) -> bool {
    matches!(argv, [exe, verb, ..] if exe.rsplit('/').next() == Some("l7r-gate") && verb == "builder-brief")
}
