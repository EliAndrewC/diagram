// The decisions' generated lists (`docs/process/<IDENT>/refs.json`) in an ejection's commits.

use std::path::Path;

use l7r_gate_process_checks::checks::process_idents::refresh_since;

use super::must;

// Each decision's `refs.json` that the tree's change against `tip` touches, written again and staged for the commit to come. Such a list
// is generated from the whole tree. As the revert or the carry merges its lines, it lacks a ledger row that names the decision and stays,
// and `check process-idents` refuses it until another change touches that decision.
// PROCESS: DECISION_FILES_HELD_TO_FORMAT.touched_lists_alone
pub(super) fn lists(tree: &Path, tip: &str) -> Result<(), String> {
    for path in refresh_since(tree, tip)? {
        must(tree, &["add", "--", &path])?;
    }
    Ok(())
}
