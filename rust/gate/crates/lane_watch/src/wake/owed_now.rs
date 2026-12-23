// The two lines the wait owes whatever the runner's state: a supervisor that gave up, and a batch too long without its fix-up.

use serde_json::json;

use super::{awaiting, awaiting_line, gave_up, owe, Wait, STALLED};

// Writes the first of the two that is due, and says whether it wrote one. A batch `parked` by the validation switch or by its
// runner is left out: nothing takes up its fix-up while it is parked, so its wait is no stall.
pub(super) fn gave_up_or_awaiting(
    w: &Wait,
    full: &[serde_json::Value],
    all: &[serde_json::Value],
    parked: bool,
) -> Result<bool, String> {
    if let Some(fields) = gave_up(full) {
        owe(w.common, &fields)?;
        return Ok(true);
    }
    let awaited = awaiting(all, (w.now)(), w.fixup_stall_s).filter(|_| !parked);
    if let Some((b, waited, repair)) = awaited {
        let said = awaiting_line(w.common, &b, waited, &repair);
        owe(
            w.common,
            &json!({"batch": b.id, "why": STALLED, "line": said}),
        )?;
        return Ok(true);
    }
    Ok(false)
}
