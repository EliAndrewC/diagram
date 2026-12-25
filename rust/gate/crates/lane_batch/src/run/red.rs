// What a carried batch's run does with a red attempt, as a loop of [`super::seam`]. In order: a red in hook suites alone has them
// run again, since they may pass by themselves; a red of the fix-up's own drops the fix-up; and what one pass can fix is asked of
// the batch's fix-up. What is still red then is told to the halving under way, or the changes it is placed on are ejected, or a
// halving begins over its candidates or over every change that ran.
//
// A red that names no unit, such as cargo failing to load the workspace, is never halved, nor halved further inside a halving. A
// halving cannot find a fault that no change holds alone, and would spend a gate on every half. The set is filed as one repair for
// each of its features instead (`sets.rs`).

use std::path::Path;

use super::seam::{drive, Action};
use super::{fixup, flaky, HandIn, Lane, Redden};
use crate::attribute::Verdict;

// What is read before the step: whether a halving is under way, whether the batch's one fix-up is spent, how many changes ran, and
// whether the red names no unit.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Desc {
    pub halving: bool,
    pub spent: bool,
    pub changes: usize,
    pub unnamed: bool,
}

// What the actor does, one call each.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Do {
    Flaky,
    OwnRed,
    Fixup,
}

// What each call returned.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outcome {
    // whether the suites passed when run again
    Flaky(bool),
    // whether the fix-up's commit was dropped for its own red
    Own(bool),
    // whether the fix-up was asked for, the verdict as it then stands, and whether a halving reads the red as green
    // ([`fixup::held`])
    Fixup {
        owed: bool,
        verdict: Verdict,
        held: bool,
    },
}

// How the step ends.
#[derive(Debug, PartialEq, Eq)]
pub enum Fin {
    // nothing more to do: the set runs again, or the run ends to wait for its fix-up
    Done,
    // the halving under way is told that its set was green or red
    Record(bool),
    // these changes are ejected, each with its units
    Eject(Vec<(usize, Vec<String>)>),
    // a halving begins over `named`, with `riders` riding; `how` is the `attribute` line's word
    Halve {
        named: Vec<usize>,
        riders: Vec<usize>,
        how: &'static str,
    },
    // a red that names no unit: every change that ran is filed, as one repair for each feature, and the batch ends
    Whole,
}

// The next call after `outs`, or the step's end.
#[must_use]
pub fn next(d: &Desc, outs: &[Outcome]) -> Action<Do, Fin> {
    let Some(last) = outs.last() else {
        return Action::Do(Do::Flaky);
    };
    match last {
        Outcome::Flaky(false) => Action::Do(Do::OwnRed),
        Outcome::Own(false) => Action::Do(Do::Fixup),
        Outcome::Flaky(true) | Outcome::Own(true) | Outcome::Fixup { owed: true, .. } => {
            Action::End(Fin::Done)
        }
        // a set red only in one-pass reds placed on its changes reads green before the batch's fix-up, its changes kept. A red in
        // no unit is filed whole inside a halving too: its halves would be red in no unit again, down to one change
        Outcome::Fixup { held, .. } if d.halving && !d.unnamed => {
            Action::End(Fin::Record(!d.spent && *held))
        }
        Outcome::Fixup { verdict, .. } => Action::End(placed(verdict, d)),
    }
}

// What the record's verdict asks of the set that `d` describes. Changes the red is placed on are ejected; candidates that a red
// unit names are halved with the others riding; a red in no unit is filed whole; otherwise every change that ran is halved.
// PROCESS: RED_BATCH_SEARCH.unnamed_red_not_split
fn placed(verdict: &Verdict, d: &Desc) -> Fin {
    let all = 0..d.changes;
    let (named, how) = match verdict {
        Verdict::Placed(on) => return Fin::Eject(on.clone()),
        Verdict::Candidates(c) => (c.clone(), "candidates"),
        Verdict::Unplaced if d.unnamed => return Fin::Whole,
        Verdict::Unplaced => (all.clone().collect(), "none"),
    };
    let riders = all.filter(|i| !named.contains(i)).collect();
    Fin::Halve { named, riders, how }
}

// Runs the step for the red attempt `out` of batch `id` over `todo` in `tree`, and gives its end, which the batch's run carries
// out (`sets.rs`). `halving` says whether one is under way and `fix` is the batch's fix-up. `out` is narrowed where some of its
// suites passed when run again.
//
// # Errors
//
// The error of the call that failed.
pub fn red(
    l: &Lane,
    id: &str,
    tree: &Path,
    todo: &[&HandIn],
    out: &mut Redden,
    (halving, fix): (bool, &mut fixup::Fix),
) -> Result<Fin, String> {
    let desc = Desc {
        halving,
        spent: fix.spent,
        changes: todo.len(),
        unnamed: out.units.is_empty(),
    };
    drive(&desc, next, |a| {
        Ok(match a {
            Do::Flaky => Outcome::Flaky(flaky::alone(l, id, tree, todo, out)?),
            Do::OwnRed => Outcome::Own(fix.own_red(l, id, &out.own)?.is_some()),
            Do::Fixup => Outcome::Fixup {
                owed: fixup::owed(l, id, tree, todo, out, halving, fix)?,
                verdict: out.verdict.clone(),
                held: fixup::held(out),
            },
        })
    })
}

#[cfg(test)]
mod tests;
