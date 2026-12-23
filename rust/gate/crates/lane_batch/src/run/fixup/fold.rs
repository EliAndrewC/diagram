// The next fix-up takes a superseded one's reds. A batch awaiting its fix-up is ended as superseded once `origin/main` holds its
// changes ([`super::stuck`]), by the correctness tier's direct route (`lane_tier/src/snapshot/direct.rs`) or by a hand push of
// `develop`. Its reds stay red on `develop`, so the next batch's gate meets them again and the lane asks for a second fix-up while
// the first one's builder may still be at work. Two builders then mend the same units, and the commit of the first conflicts with
// the second's.
//
// So when the lane asks for a fix-up ([`super::ask`]), every fix-up ended superseded since the last one it asked ([`pending`]) is
// folded into it ([`fold`]):
//
// - Its units are amended into the new entry (`repairs::amend`), so that the one builder mends them all; all but those a gate
//   measures, below.
// - A commit it already handed in is parked off the done refs that a carry spends (`l7r_gate_land_carry::folded::park`) and named
//   in the `owed` line as that builder's head start.
// - One [`folded::EVENT`] line is written, which a later hand-in of the superseded fix-up reads to park its commit the same way
//   (the hand-in crate's `hand_in/fixup/ended.rs`).
//
// The superseded commit is not put at the next batch's ref instead, because its parent is the superseded batch as carried and not
// the new one, and the batch's one fix-up would be spent on a commit that nobody built for its reds. The cost is that a builder
// still at work when the fold is made is told by the `owed` line but not stopped by the lane; its later hand-in is parked, never
// carried.
//
// A red that a gate measures is left out ([`remeasured`]): a lint, a format, a test or a coverage unit (the steps of
// `across::KEEPS`) and a guard message. It was measured at the superseded batch's own base, and may have been mended since; folded,
// it would send a builder after a fault that is gone. The next batch's own gate runs every crate and suite at develop's tip anyway,
// so what is still red there is filed into this same entry, at the attempt's end or while it runs (`super::append`). A builder
// briefed while that gate runs hears of such a red only once the gate reaches it. A tier review's finding is folded, since no later
// gate shows it again. A first-pass row and a unit of any other form are folded too, since [`remeasured`] does not know them as a
// gate's measure. The `folded` line names the ones left (`left`).

use serde_json::{json, Value};

use l7r_gate_land_carry::folded;

use super::{entry_of, stuck, KIND};
use crate::log;
use crate::repairs;
use crate::run::{short, Lane};

// Each fix-up (`repair`, `batch`) among the lane's `lines` that the lane ended as superseded since the last fix-up it asked and has
// not folded yet. A `fixup` line of a batch not among them clears them, since asking for that fix-up folded them.
#[must_use]
pub fn pending(lines: &[Value]) -> Vec<(String, String)> {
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

// Folds every [`pending`] superseded fix-up into repair `r`, just filed for batch `batch` (the module's doc): its units amended
// into `r`'s entry, its commit parked, its [`folded::EVENT`] line written. Returns the words that the `owed` line asking for `r`
// adds, "" where none was folded.
//
// # Errors
//
// The entry or a line that could not be written.
pub fn fold(l: &Lane, r: &str, batch: &str) -> Result<String, String> {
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

// Whether `unit` is a red a gate measures (the module's doc): a guard message, or a crate's or a file's step of `across::KEEPS`
// (lint, format, test, cover-run). Never a first-pass row, whose text may end in a step's word.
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
