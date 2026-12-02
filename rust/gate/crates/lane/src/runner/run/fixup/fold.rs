//! THE NEXT FIX-UP TAKES A SUPERSEDED ONE'S REDS (feature 468 T58). A batch awaiting its fix-up is ended as superseded once
//! `origin/main` holds its changes ([`super::stuck`]) - on 2026-12-01/02 lane-72 to lane-83, each by the correctness tier's direct
//! route of a `[blocking]` hand-in (`snapshot/direct.rs`, check-592, -602, -605, -611, -619) or the session's hand push of
//! `develop` while main stalled behind the lane (lane-72 to lane-74). Its reds stayed red on `develop`, so the next batch's gate met
//! them again and the lane asked a second fix-up for them while the first builder still worked: r124, r126, r127 and r128 owed the
//! same lint, coverage and guard-message units, r126 handed in 13 s before r127 was asked, and every hand carry of a superseded
//! fix-up's commit (467 T44, 468 T57, 463 T125, 474 T34) stopped on 1 to 10 conflicts against the later fix-up's fix of them.
//!
//! So when the lane asks a fix-up ([`super::ask`]), every fix-up ended superseded since the last one it asked ([`pending`]) is
//! FOLDED into it ([`fold`]): its units amended into the new entry (`repairs::amend`), so the one builder mends them all, a review
//! finding of the superseded batch's too (no later gate shows that one again); a commit it already handed in PARKED off the done
//! refs a carry spends (`l7r_gate_land::land::folded::park`) and named in the `owed` line as that builder's head start; and one
//! [`folded::EVENT`] line, which a hand-in of the superseded fix-up made after it reads to park its commit the same way (the land
//! crate's `hand_in/fixup/ended.rs`). A DECISION: fold into the next fix-up, not hand the superseded commit to the next batch's
//! ref, because its parent is the superseded batch as carried, not the new one, and the one-fix-up rule would spend the batch's
//! fix-up on a commit nobody built for its own reds. The cost: a builder still at work when the fold is made is told by the `owed` line, not
//! stopped by the lane; its later hand-in is parked, never carried.

use serde_json::{json, Value};

use l7r_gate_land::land::folded;

use super::{entry_of, stuck, KIND};
use crate::log;
use crate::repairs;
use crate::runner::run::{short, Lane};

/// Each fix-up (`repair`, `batch`) among the lane's `lines` that the lane ended as superseded since the last fix-up it asked, not
/// folded yet: a `fixup` line of a batch not among them clears them (folded into that one, or ended before the fold was built).
pub(super) fn pending(lines: &[Value]) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = Vec::new();
    for (i, x) in lines.iter().enumerate() {
        if x["event"] == KIND && !out.iter().any(|(_, b)| x["batch"] == b.as_str()) {
            out.clear();
        }
        if x["event"] == folded::EVENT {
            out.retain(|(r, _)| x["repair"] != r.as_str());
        }
        if x["event"] != "landed" || x["ended"]["why"] != stuck::SUPERSEDED {
            continue;
        }
        let Some(b) = x["batch"].as_str() else {
            continue;
        };
        let repair = lines[..i]
            .iter()
            .rev()
            .find(|y| y["event"] == KIND && y["batch"] == b)
            .and_then(|y| y["repair"].as_str());
        if let Some(r) = repair {
            out.push((r.to_owned(), b.to_owned()));
        }
    }
    out
}

/// The commit fix-up `repair` was answered with: the last `done` line of the pool's log naming it (`repair_of`).
fn answered(l: &Lane, repair: &str) -> Option<String> {
    let pool = log::lines_of(&l.common.join(l7r_shared::builder_queue::LOG));
    pool.iter()
        .rev()
        .find(|x| x["event"] == "done" && x["repair_of"] == repair)
        .and_then(|x| x["commit"].as_str())
        .map(str::to_owned)
}

/// THE FOLD (the module's doc): every [`pending`] superseded fix-up folded into repair `r`, just filed for batch `batch` - its units
/// amended into `r`'s entry, its commit parked, its [`folded::EVENT`] line written. The words the `owed` line asking `r` adds, ""
/// where none was folded.
///
/// # Errors
///
/// The entry or a line that could not be written.
pub(super) fn fold(l: &Lane, r: &str, batch: &str) -> Result<String, String> {
    let mut said = Vec::new();
    for (was, of) in pending(&log::read(l.common)) {
        let units: Vec<String> = entry_of(l, &was)["units"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
            .map(str::to_owned)
            .collect();
        let added = repairs::amend(l.common, r, &units)?;
        let commit = answered(l, &was);
        let parked = commit
            .as_deref()
            .map(|c| folded::park(l.common, c, &of))
            .unwrap_or_default();
        let head = format!(
            "fix-up {was} of batch {of}, ended superseded, folded in ({} red(s) added)",
            added.len()
        );
        let tail = match &commit {
            Some(c) if !parked.is_empty() => format!(
                "its commit {} parked at {}{of}, off the done refs a carry spends - no carry; give this fix-up's builder it as a head start: git cherry-pick -n {c}",
                short(c),
                folded::KEPT
            ),
            Some(c) => format!("its commit {} stands on no done ref (carried already)", short(c)),
            None => format!("its builder, where still at work, stops now - tell it: a hand-in of its work is parked at {}{of} for this fix-up, never carried", folded::KEPT),
        };
        said.push(format!("{head}: {tail}"));
        l.append(
            folded::EVENT,
            &json!({"repair": was, "batch": of, "into": r, "into_batch": batch, "units": added, "commit": commit, "parked": parked}),
        )?;
    }
    Ok(if said.is_empty() {
        String::new()
    } else {
        format!("; {}", said.join("; "))
    })
}

#[cfg(test)]
mod tests;
