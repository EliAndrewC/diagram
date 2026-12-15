//! A filing into a closed feature (470 T153), moved out of `task_add.rs` at the 1,000-line bar by 477 T542.

use std::fmt::Write as _;
use std::path::Path;

use crate::Reply;

/// A FILING INTO A CLOSED FEATURE (470 T153): a filing kept (`said` green) into a feature whose spec's `**Status**:` closes it
/// (`l7r_shared::speckit::CLOSING`) is said unoffered, the filing kept - no walk of the scheduling policy offers such a box
/// (`l7r_shared::builder_queue::policy::closed`), and on 2026-12-05 four sat unseen (467 T60, T61; 464 T179, T180). A DECISION of T153:
/// said, not refused - a finding in a closed feature's code is still a defect of that feature - and the spec's Status is not rewritten
/// here: it is the spec's word, changed by an amendment.
pub(super) fn closed(d: &Path, tid: &str, mut said: Reply) -> Reply {
    let text = std::fs::read_to_string(d.join("spec.md")).unwrap_or_default();
    if said.code != 0 || !l7r_shared::speckit::closed_text(&text) {
        return said;
    }
    let status = text
        .lines()
        .find_map(|l| l.trim().strip_prefix("**Status**:"))
        .map(str::trim)
        .unwrap_or_default();
    let status: String = status.chars().take(80).collect();
    let name = d.file_name().unwrap_or_default().to_string_lossy();
    let _ = writeln!(said.stdout, "task-add: {tid} is filed into {name}, whose spec's Status closes it ({status}): no walk of the scheduling policy offers its box, and make builder-next names it passed over only when it has no pick - reopen the feature's Status (a spec amendment) or move the box to an open feature (470 T153)");
    said
}
