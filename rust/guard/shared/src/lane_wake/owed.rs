//! THE DISPATCH THE LANE OWES ITS COORDINATOR (feature 464 T66; FR-012 as amended 2026-11-29, "A review or fix-up check owed
//! reaches the session at once"): the lane's last open batch awaiting its tier review or its fix-up's check - its last `owed` line
//! carrying the review's bundle (`lane_log::REVIEW_FIELD`) - whose reply is not yet recorded in the findings log. Read by
//! `pool-idle-hooks`' lane rule, which holds the coordinator's Stop until the session has dispatched it. WHY: the batch's gate now
//! runs beside the review (the lane crate's `runner::run::snapshot::review`), so the review is the batch's critical path - 5 to 18
//! minutes a batch on lane-17 to lane-24 (observed 2026-11-29, T66) - and a turn that ends over it without the dispatch holds main.
//!
//! The reply is read the easier way (labeled): a `reviewed` line of the batch answers the review, a `fixed` or `voided` line under
//! the fix-up's commit its check - the lane crate's `tier_review::state` and `checked` as far as "is a reply recorded" goes, the
//! guard reaching no gate crate. The dispatch is read from the session's transcript: an `Agent` (or `Task`) call whose prompt names
//! the bundle's path, as the `owed` line's dispatch says it.

use std::path::Path;

use serde_json::Value;

use super::{dir, FILE};
use crate::lane_log::{batches, lines_of, Batch, BatchState, REVIEW_FIELD};

/// The tier review's findings log, in the lane's directory (the reviews crate's `tier_review::FILE`).
pub const FINDINGS: &str = "findings.jsonl";

/// A dispatch owed: its batch, the bundle its prompt reads, and the lane's `owed` line that names it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Owed {
    pub batch: String,
    pub bundle: String,
    pub line: String,
}

/// The dispatch the lane under the git common directory `common` owes (the module's doc); none where its last open batch awaits no
/// review or check, or the reply is recorded.
#[must_use]
pub fn dispatch_owed(common: &Path) -> Option<Owed> {
    let lane = lines_of(&dir(common).join(FILE));
    let b = batches(&lane).into_iter().rev().find(Batch::open)?;
    if b.state != BatchState::Reviewing {
        return None;
    }
    let last = b
        .lines
        .iter()
        .rev()
        .find(|x| x["event"] == "owed" && x[REVIEW_FIELD].is_string())?;
    let findings = lines_of(&dir(common).join(FINDINGS));
    let mut own = findings.iter().filter(|l| l["batch"] == b.id.as_str());
    let replied = match last["fixup"].as_str() {
        Some(c) => {
            own.any(|l| l["commit"] == c && (l["event"] == "fixed" || l["event"] == "voided"))
        }
        None => own.any(|l| l["event"] == "reviewed"),
    };
    (!replied).then(|| Owed {
        batch: b.id.clone(),
        bundle: last[REVIEW_FIELD].as_str().unwrap_or_default().to_owned(),
        line: last["line"].as_str().unwrap_or_default().to_owned(),
    })
}

/// Whether the transcript at `transcript` holds an `Agent` or `Task` call whose prompt names `bundle`; false where it cannot be read.
#[must_use]
pub fn dispatched(transcript: &Path, bundle: &str) -> bool {
    let text = std::fs::read_to_string(transcript).unwrap_or_default();
    text.lines()
        .filter(|l| l.contains(bundle))
        .filter_map(|l| serde_json::from_str::<Value>(l).ok())
        .filter(|r| r["type"] == "assistant")
        .any(|r| {
            r.pointer("/message/content")
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
                .any(|x| {
                    x["type"] == "tool_use"
                        && (x["name"] == "Agent" || x["name"] == "Task")
                        && x["input"]["prompt"]
                            .as_str()
                            .is_some_and(|p| p.contains(bundle))
                })
        })
}
