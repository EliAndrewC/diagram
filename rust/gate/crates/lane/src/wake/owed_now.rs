//! [`wait`](super::wait)'s two lines owed whatever the runner's state (fix-up r527, out of `wake.rs` at clippy's 100-line bar and
//! the file's 1,000-line bar).

use serde_json::json;

use super::{awaiting, awaiting_line, gave_up, owe, Wait, STALLED};

/// The two lines: a supervisor past its cap - either runner's - said once a gave-up line (486 T12), and a batch awaiting its fix-up past its own bound (461 T120);
/// true where one was written.
pub(super) fn gave_up_or_awaiting(
    w: &Wait,
    full: &[serde_json::Value],
    all: &[serde_json::Value],
) -> Result<bool, String> {
    if let Some(fields) = gave_up(full) {
        owe(w.common, &fields)?;
        return Ok(true);
    }
    if let Some((b, waited, repair)) = awaiting(all, (w.now)(), w.fixup_stall_s) {
        let said = awaiting_line(w.common, &b, waited, &repair);
        owe(
            w.common,
            &json!({"batch": b.id, "why": STALLED, "line": said}),
        )?;
        return Ok(true);
    }
    Ok(false)
}
