// THE LOGS' LINES A READER READS, KEPT BY THE LOGS' GROWTH (477 T371): the lane's reader over [`l7r_base::kept_file`]'s index, which
// holds the rules of it (494 T39 moved the index there, under the transcript's reader too). It stays beside the tail reader it asks
// first and the parse it ends with.
// GUARD_EDIT_OK: feature 494 T39 - the kept index moved to a lower module, no behavior changed

use std::path::Path;

use serde_json::Value;

// The lines of `file` holding one of `tokens` (as [`super::lines_with`] keeps them), parsed in order; the index of them kept under
// `common`'s [`CACHE`](l7r_base::kept_file::CACHE) and folded over only the bytes appended since. None for a missing file.
#[must_use]
pub fn lines_kept(file: &Path, common: &Path, tokens: &[&str]) -> Vec<Value> {
    #[cfg(any(test, feature = "test-env"))]
    super::PARSED.with_borrow_mut(|p| p.push(file.to_path_buf()));
    if let Some(kept) = super::tail::lines_holding(file, tokens) {
        return kept; // GUARD_EDIT_OK: 477 T733 - while the tail reader is on, its kept rows serve, no index read or written
    }
    super::parse_lines(&l7r_base::kept_file::text_kept(file, common, tokens))
}
