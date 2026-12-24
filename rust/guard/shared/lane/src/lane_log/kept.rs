// The lines of a log that a reader needs, kept so that a read costs only what the log grew by. This is the lane's reader over the index of
// [`l7r_base::kept_file`], which holds the index's rules; it stands beside the tail reader, which it asks first, and the parse it ends
// with.

use std::path::Path;
use std::sync::Arc;

use serde_json::Value;

use super::tail::Rows;

// The lines of `file` holding one of `tokens` (as [`super::lines_with`] keeps them), parsed in order; the index of them kept under
// `common`'s [`CACHE`](l7r_base::kept_file::CACHE) and folded over only the bytes appended since. None for a missing file.
#[must_use]
pub fn lines_kept(file: &Path, common: &Path, tokens: &[&str]) -> Vec<Value> {
    #[cfg(any(test, feature = "test-env"))]
    super::PARSED.with_borrow_mut(|p| p.push(file.to_path_buf()));
    if let Some(kept) = super::tail::lines_holding(file, tokens) {
        return kept;
    }
    super::parse_lines(&l7r_base::kept_file::text_kept(file, common, tokens))
}

// [`lines_kept`] shared: while the logs are kept parsed ([`super::tail::enable`]), the kept rows themselves, not a copy. They hold the
// lines with none of `tokens` too, which the caller's readers pass over ([`super::lines_with`]). WHY: a runner's sweeps ask at every poll,
// from several threads, and nearly every line holds a token, so each copy was a second log of over 100 MB.
#[must_use]
pub fn rows_kept(file: &Path, common: &Path, tokens: &[&str]) -> Arc<Rows> {
    if super::tail::on() {
        return super::tail::rows(file);
    }
    Arc::new(lines_kept(file, common, tokens).into())
}
