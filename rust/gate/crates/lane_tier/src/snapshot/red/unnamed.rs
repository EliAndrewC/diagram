// A red that no change is named for wakes the session at once. Its bisection runs a prefix at a time, each as long as a snapshot,
// and says nothing until it ends, so the session would not hear of the red for an hour or more. One `owed` line is written as the
// bisection starts, marked `unnamed`; the bisection goes on, and its ejection is owed as any other. A snapshot of one change says
// nothing here: no prefix is run, and the ejection's line follows at once.

use serde_json::json;

use super::{line, short, Snap, Tier, RED};

// The line of the red snapshot `snap`, about to be bisected.
pub(super) fn said(t: &Tier, snap: &Snap) -> Result<(), String> {
    if snap.chain.len() < 2 {
        return Ok(());
    }
    let text = format!(
        "lane: the correctness tier's snapshot {} ({}) is red in {} and its output names no change - bisecting its {} changes now, a prefix at a time, develop held at {} until then; where its output {} shows the cause, its fix handed in on staging ends the wait sooner",
        snap.id,
        short(snap.s),
        snap.red.join(", "),
        snap.chain.len(),
        short(snap.d),
        snap.attempt.display()
    );
    line(
        t.common,
        "owed",
        &json!({"id": snap.id, "snapshot": snap.s, "why": RED, "unnamed": true, "line": text}),
    )
}
