// A change that still owes a claims check, held out before the gate. The landing would refuse such a change only within an attempt,
// and after the whole gate where another claims check is in flight, which is an attempt lost for everything in it.
//
// A claim bears on a change as the gate itself reads it (`l7r_gate_claims::claims::owed_in`): by the claim's unit file, or by a
// question page that its check reads and the change edited. The change is held out as a hold in the first pass holds one after the
// gate ([`super::out`]): it stays on `staging` and `develop` for the batch after its claims round is recorded, and the rest land
// past it.
//
// A claim that a check in flight is judging (`claims::in_flight_keys`, the keys its bundle names) does not hold, because the gate
// waits for that check, which may record it. One that no check in flight judges does hold, even while other checks run: the gate
// would wait for those to the end and find this one still owed. A bundle whose keys cannot be read covers no claim.

use std::collections::BTreeSet;
use std::path::Path;

use l7r_gate_claims::claims::Owed;

use super::super::change_of;
use super::HandIn;

// The commands of the claims round, which the hold's `owed` line names as what clears it.
pub(super) const COMMANDS: [&str; 4] = [
    "make claims-triage",
    "make claims-bundle OWED=1",
    "make claims-triaged",
    "make claims-checked",
];

// A row names this many of a change's owed claims and counts the rest, so that the `owed` line stays one line. A guess, for
// reading's sake.
// PROCESS: GUESS
const NAMED: usize = 3;

// What the hold reads, as functions so that a test can answer them: a change's files, the owed claims that some files bear on, the
// claims that the checks in flight judge.
pub(super) struct Reads<'a> {
    pub files: &'a dyn Fn(&HandIn) -> Vec<String>,
    pub owed: &'a dyn Fn(&[String]) -> Vec<Owed>,
    pub tree: &'a Path,
    pub in_flight: &'a dyn Fn(&Path) -> BTreeSet<String>,
}

// Each change of `todo` that bears on an owed claim no check in flight judges, by its index, and its row, read in the candidate
// `tree`. A reading that fails holds nothing, since the gate still refuses behind it. Public for the lane's flow test.
// PROCESS: CLAIMS_REFUSAL_ROUTED_EARLY.owing_change_held_out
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

// [`held`] over what `r` reads. The owed claims are asked for once, over every change's files together.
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

// A held change's row: its tasks and its owed claims as the gate says them, the first [`NAMED`] in full and the rest counted.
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
