// A red that no change is named for wakes the session at once. Its bisection runs a prefix at a time, each as long as a snapshot,
// and says nothing until it ends, so the session would not hear of the red for an hour or more. One `owed` line is written as the
// bisection starts, marked `unnamed`; the bisection goes on, and its ejection is owed as any other. A snapshot of one change says
// nothing here: no prefix is run, and the ejection's line follows at once.

use karo_lane::lane_log::promotion::UNNAMED;
use serde_json::json;

use super::{line, short, tip, Snap, Tier, RED};

// The line of the red snapshot `snap`, about to be bisected.
pub(super) fn said(t: &Tier, snap: &Snap) -> Result<(), String> {
    if snap.chain.len() < 2 {
        return Ok(());
    }
    // no more is promised than `tip.rs` can ask
    let ends = if tip::askable(t, snap) {
        "ends the wait sooner"
    } else {
        "ends the wait sooner only where its subject names the snapshot, since no short run answers this red; one that touches the files of the change at fault is tried with it before it is ejected"
    };
    let text = format!(
        "lane: the correctness tier's snapshot {} ({}) is red in {} {UNNAMED} - bisecting its {} changes now, a prefix at a time, develop held at {} until then; where its output {} shows the cause, its fix handed in on staging {}",
        snap.id,
        short(snap.s),
        snap.red.join(", "),
        snap.chain.len(),
        short(snap.d),
        snap.attempt.display(),
        ends
    );
    line(
        t.common,
        "owed",
        &json!({"id": snap.id, "snapshot": snap.s, "why": RED, "unnamed": true, "line": text}),
    )
}
