// THE NEXT FIX-UP TAKES A SUPERSEDED ONE'S REDS (feature 468 T58). A batch awaiting its fix-up is ended as superseded once
// `origin/main` holds its changes ([`super::stuck`]) - on 2026-12-01/02 lane-72 to lane-83, each by the correctness tier's direct
// route of a `[blocking]` hand-in (`lane_tier/src/snapshot/direct.rs`, check-592, -602, -605, -611, -619) or the session's hand push of
// `develop` while main stalled behind the lane (lane-72 to lane-74). Its reds stayed red on `develop`, so the next batch's gate met
// them again and the lane asked a second fix-up for them while the first builder still worked: r124, r126, r127 and r128 owed the
// same lint, coverage and guard-message units, r126 handed in 13 s before r127 was asked, and every hand carry of a superseded
// fix-up's commit (467 T44, 468 T57, 463 T125, 474 T34) stopped on 1 to 10 conflicts against the later fix-up's fix of them.
//
// So when the lane asks a fix-up ([`super::ask`]), every fix-up ended superseded since the last one it asked ([`pending`]) is
// FOLDED into it ([`fold`]): its units amended into the new entry (`repairs::amend`), so the one builder mends them all, a review
// finding of the superseded batch's too (no later gate shows that one again) - those a gate measures left to it (468 T84, below); a commit it already handed in PARKED off the done
// refs a carry spends (`l7r_gate_land::land::folded::park`) and named in the `owed` line as that builder's head start; and one
// [`folded::EVENT`] line, which a hand-in of the superseded fix-up made after it reads to park its commit the same way (the land
// crate's `hand_in/fixup/ended.rs`). A DECISION: fold into the next fix-up, not hand the superseded commit to the next batch's
// ref, because its parent is the superseded batch as carried, not the new one, and the one-fix-up rule would spend the batch's
// fix-up on a commit nobody built for its own reds. The cost: a builder still at work when the fold is made is told by the `owed` line, not
// stopped by the lane; its later hand-in is parked, never carried.
//
// ONLY WHAT NO LATER GATE SHOWS AGAIN IS FOLDED (468 T84; lane-73's r113, 2026-12-01: its units were measured at its own base,
// which lacked lane-72's fix-up r112 (6edb180b7a), so `pages/src/runner.rs`'s coverage reds r112 had already mended were filed as
// 467 T46 and a builder spent a handout finding them done; 463 T137 and 469 T06 went the same way that day). A red a gate measures -
// a lint, a format, a test or a coverage unit (`across::KEEPS`' steps) and a guard message - is LEFT ([`remeasured`]): the next
// batch's own gate runs every crate and every suite at develop's tip, so what is still red there it shows and files into this same
// entry (at the attempt's end, or streamed while it runs, `super::append`), and what was mended since is never asked again. A tier
// review's finding, a first-pass row and a unit of no known form are folded as before. The `folded` line names the left ones
// (`left`). A DECISION: the next gate as the re-measurement, not a run of its own at the fold - the same tip, every crate, already
// paid for; the cost, a builder briefed while the gate still runs hears of a still-red one only when the gate reaches it.

use serde_json::{json, Value};

use l7r_gate_land::land::folded;

use super::{entry_of, stuck, KIND};
use crate::log;
use crate::repairs;
use crate::run::{short, Lane};

// Each fix-up (`repair`, `batch`) among the lane's `lines` that the lane ended as superseded since the last fix-up it asked, not
// folded yet: a `fixup` line of a batch not among them clears them (folded into that one, or ended before the fold was built).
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

// The commit fix-up `repair` was answered with: the last `done` line of the pool's log naming it (`repair_of`).
fn answered(l: &Lane, repair: &str) -> Option<String> {
    let pool = log::lines_of(&l.common.join(l7r_base::names::POOL_LOG));
    pool.iter()
        .rev()
        .find(|x| x["event"] == "done" && x["repair_of"] == repair)
        .and_then(|x| x["commit"].as_str())
        .map(str::to_owned)
}

// What one superseded fix-up's fold came to: how many of its reds were added to the new entry and left to the next gate, the commit
// it was answered with, and whether that was parked off a done ref.
struct Folded<'a> {
    added: usize,
    left: usize,
    commit: Option<&'a str>,
    parked: bool,
}

impl Folded<'_> {
    // The words the `owed` line says of fix-up `was` of batch `of`, so folded.
    fn words(&self, was: &str, of: &str) -> String {
        let gate = if self.left == 0 {
            String::new()
        } else {
            format!(
                "; {} a gate measures left to this batch's gate at develop's tip, which shows again each still red",
                self.left
            )
        };
        let head = format!(
            "fix-up {was} of batch {of}, ended superseded, folded in ({} red(s) added{gate})",
            self.added
        );
        let tail = match self.commit {
            Some(c) if self.parked => format!(
                "its commit {} parked at {}{of}, off the done refs a carry spends - no carry; give this fix-up's builder it as a head start: git cherry-pick -n {c}",
                short(c),
                folded::KEPT
            ),
            Some(c) => format!("its commit {} stands on no done ref (carried already)", short(c)),
            None => format!("its builder, where still at work, stops now - tell it: a hand-in of its work is parked at {}{of} for this fix-up, never carried", folded::KEPT),
        };
        format!("{head}: {tail}")
    }
}

// THE FOLD (the module's doc): every [`pending`] superseded fix-up folded into repair `r`, just filed for batch `batch` - its units
// amended into `r`'s entry, its commit parked, its [`folded::EVENT`] line written. The words the `owed` line asking `r` adds, ""
// where none was folded.
//
// # Errors
//
// The entry or a line that could not be written.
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
        let (left, owed): (Vec<String>, Vec<String>) =
            units.into_iter().partition(|u| remeasured(u));
        let added = repairs::amend(l.common, r, &owed)?;
        let commit = answered(l, &was);
        let parked = commit
            .as_deref()
            .map(|c| folded::park(l.common, c, &of))
            .unwrap_or_default();
        let one = Folded {
            added: added.len(),
            left: left.len(),
            commit: commit.as_deref(),
            parked: !parked.is_empty(),
        };
        said.push(one.words(&was, &of));
        l.append(
            folded::EVENT,
            &json!({"repair": was, "batch": of, "into": r, "into_batch": batch, "units": added, "left": left, "commit": commit, "parked": parked}),
        )?;
    }
    Ok(if said.is_empty() {
        String::new()
    } else {
        format!("; {}", said.join("; "))
    })
}

// Whether `unit` is a red a gate measures (the module's doc, 468 T84): a guard message, or a crate's or a file's step of
// `across::KEEPS` (lint, format, test, cover-run) - never a first-pass row, whose text may end in a step's word.
fn remeasured(unit: &str) -> bool {
    if unit.starts_with(crate::attribute::MESSAGE_UNIT) {
        return true;
    }
    !unit.starts_with(crate::attribute::ROW_UNIT)
        && super::across::KEEPS
            .iter()
            .any(|(step, ..)| unit.strip_suffix(step).is_some_and(|d| d.ends_with(' ')))
}

#[cfg(test)]
mod tests;
