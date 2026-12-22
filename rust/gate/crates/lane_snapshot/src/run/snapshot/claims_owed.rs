// A CHANGE STILL OWING A CLAIMS CHECK, HELD BEFORE THE GATE (497 T59): a change of the batch that a claim the claims gate would refuse
// as owed bears on (`l7r_gate_claims::claims::owed_in`, the gate's own reading: by the claim's unit file, or a question page its check
// reads that the change edited) is held out before the gate, as a first-pass filing hold holds it after one (`attribute::filing`,
// 462 T636; [`super::out`]): it stays on `staging` and `develop` for the snapshot's batch after its claims round is recorded, the
// rest landing past it. A claim a check in flight is judging (`claims::in_flight_keys`, the keys its bundle names) does not hold:
// the gate waits for that check (`land_run`'s `claims_wait.rs`), which may record it. A claim no check in flight judges does, though
// other checks are in flight: the gate's wait for them ends with it still owed, its whole wait spent; a bundle whose keys cannot be
// read covers no claim. WHY: lane-621 (2026-12-20T05:54Z) ran 14.3 minutes, 11 changes in it, to meet 496 T12's 2 owed claims at
// claims-gate.sh and hold T12 out then; T12's builder had said them in its report alone.

use std::collections::BTreeSet;
use std::path::Path;

use l7r_gate_claims::claims::Owed;

use super::super::change_of;
use super::HandIn;

// The commands the hold's row names, the claims round's, as the lane's owed line names a filing hold's.
pub(super) const COMMANDS: [&str; 4] = [
    "make claims-triage",
    "make claims-bundle OWED=1",
    "make claims-triaged",
    "make claims-checked",
];

// A row names this many of a change's owed claims and counts the rest, so the owed line stays one line (GUESS knob, a reading aid).
// PROCESS: GUESS
const NAMED: usize = 3;

// What the hold reads, a seam for its tests: a change's files, the claims owed that some files bear on, the claims the checks in
// flight judge.
pub(super) struct Reads<'a> {
    pub files: &'a dyn Fn(&HandIn) -> Vec<String>,
    pub owed: &'a dyn Fn(&[String]) -> Vec<Owed>,
    pub tree: &'a Path,
    pub in_flight: &'a dyn Fn(&Path) -> BTreeSet<String>,
}

// Each change of `todo` that a claim owed and judged by no check in flight bears on, by its index, and its row - read in the candidate `tree`; a
// reading that fails holds nothing, the gate's own refusal still standing behind it. Public for the flow test (`lane`'s
// `flow/tests/claims_owed.rs`).
#[must_use]
pub fn held(tree: &Path, todo: &[&HandIn]) -> Vec<(usize, String)> {
    let files = |h: &HandIn| change_of(tree, h, false).files;
    let owed = |f: &[String]| l7r_gate_claims::claims::owed_in(tree, f).unwrap_or_default();
    held_by(
        todo,
        &Reads {
            files: &files,
            owed: &owed,
            tree,
            in_flight: &l7r_gate_claims::claims::in_flight_keys,
        },
    )
}

// [`held`] over what `r` reads: the claims owed asked once, over every change's files together.
pub(super) fn held_by(todo: &[&HandIn], r: &Reads) -> Vec<(usize, String)> {
    let each: Vec<Vec<String>> = todo.iter().map(|h| (r.files)(h)).collect();
    let mut all: Vec<String> = each.iter().flatten().cloned().collect();
    all.sort();
    all.dedup();
    let due = (r.owed)(&all);
    if due.is_empty() {
        return Vec::new();
    }
    let judged = (r.in_flight)(r.tree);
    let mut out = Vec::new();
    for (i, h) in todo.iter().enumerate() {
        let mine: Vec<&Owed> = due
            .iter()
            .filter(|o| !judged.contains(&o.key) && o.by.iter().any(|f| each[i].contains(f)))
            .collect();
        if !mine.is_empty() {
            out.push((i, row(h, &mine)));
        }
    }
    out
}

// A held change's row: its tasks, its owed claims as the gate says them (the first [`NAMED`], the rest counted) and the round's route.
fn row(h: &HandIn, mine: &[&Owed]) -> String {
    let said: Vec<String> = mine
        .iter()
        .take(NAMED)
        .map(|o| format!("owed ({}): {}", o.why, o.key))
        .collect();
    let more = mine.len().saturating_sub(NAMED);
    let more = if more == 0 {
        String::new()
    } else {
        format!(" and {more} more")
    };
    format!(
        "{} {}: held before the gate - {} claim(s) it changed owe a check that no check in flight judges: {}{more} (497 T59)",
        h.feature,
        h.tasks.join(" "),
        mine.len(),
        said.join(" | ")
    )
}

#[cfg(test)]
mod tests;
