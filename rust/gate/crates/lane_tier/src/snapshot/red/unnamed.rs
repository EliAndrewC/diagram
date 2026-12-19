// A RED NO CHANGE IS NAMED FOR WAKES THE SESSION AT ONCE (489 T99): its bisection runs a prefix at a time, each as long as a
// snapshot, and said nothing until it ended - check-3179's attribution came at 22:27:51Z on 2026-12-18, its first prefix ended at
// 22:42:53Z, and the session first heard of the red at 22:40Z, from the frozen tier's 30-minute line, which said it `was not run
// again`. One `owed` line as the bisection starts, marked `unnamed`; the bisection goes on and its ejection is owed as before. A
// snapshot of one change says nothing here: no prefix is run, and the ejection's line follows at once.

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
