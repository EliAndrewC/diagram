// THE END OF A BUILDER THAT LEFT A HANDOFF to the one after it, as at its context cap: that builder, or the reviewer of its restart,
// reads the handoff, so nothing is the session's to do and the end stands in the log alone ([`super::ended`] marks it shown). Said
// before as "it wrote no report", it read as a loss. One taken on that left neither a report nor a handoff says so in
// the log and wakes no one either: the next builder is told to read the tree's changes, and a third such end is reviewed. The last resume spent with no reviewer started wakes by `resume::Again`'s own words.

use std::path::{Path, PathBuf};

use serde_json::Value;

use super::{restart, resume};

// What an end owes whose builder wrote no report.
pub const NO_REPORT: &str = "it wrote no report";

// The handoff that the builder of dispatch line `d` left, the last by name where it left several; none where it left none.
// PROCESS: POOL_TREES_KEPT_BUSY.runner_dispatches
pub(super) fn left(at: restart::At<'_>, d: &Value) -> Option<PathBuf> {
    resume::handoffs(at, &[d]).pop()
}

// What the end of a builder that another took on says it owes: `owes`, with the handoff `left`, which stands in place of a report never
// written; or, where `lost`, that it left neither.
pub(super) fn words(owes: String, left: Option<&Path>, lost: bool) -> String {
    match left {
        Some(h) if owes == NO_REPORT => format!("it wrote its handoff {}", h.display()),
        Some(h) => format!("{owes}; its handoff {}", h.display()),
        None if lost => format!("{owes} and no handoff"),
        None => owes,
    }
}
