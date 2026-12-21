// THE CARRIED BATCH'S RED BEHIND THE SEAM (feature 491 T06; plan D1, D6): what a batch's run does with a red attempt, as [`super::seam`]'s
// loop, in the order `flaky::red` and `run_batch` had inline, unchanged: the hooks-only red's re-run (461 T125), the fix-up's own red
// (461 T156), the fix-up asked (461 T120); then, what is still red: told to a halving under way (461 T24), the changes it is placed
// on ejected (461 T15), or a halving begun over its candidates (461 T78) or over every change that ran - but a red that names NO UNIT
// (cargo's workspace load, a preflight) is never halved, nor halved further inside a halving (499 T48, as 499 T34 for the snapshot batch): a halving cannot find a fault no
// change holds alone, and lane-628 ran 15 attempts over two hours halving one; the set is ONE repair, `sets.rs` filing it.

use std::path::Path;

use super::seam::{drive, Action};
use super::{fixup, flaky, HandIn, Lane, Redden};
use crate::attribute::Verdict;

// THE DESCRIPTION the reader reads before the step: a halving under way, the batch's one fix-up spent, how many changes ran, and
// whether the red names no unit (499 T48).
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub(super) struct Desc {
    pub halving: bool,
    pub spent: bool,
    pub changes: usize,
    pub unnamed: bool,
}

// What the actor does, one call each.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Do {
    Flaky,
    OwnRed,
    Fixup,
}

// What each call returned.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Outcome {
    // the re-run green
    Flaky(bool),
    // the fix-up's commit dropped for its own red
    Own(bool),
    // the fix-up asked; the verdict as it then stands, and whether the red is one a halving reads green ([`fixup::held`])
    Fixup {
        owed: bool,
        verdict: Verdict,
        held: bool,
    },
}

// How the step ends.
#[derive(Debug, PartialEq, Eq)]
pub(super) enum Fin {
    // nothing more: the set runs again, or the run ends for its fix-up
    Done,
    // the halving under way told its set was green or red
    Record(bool),
    // the changes, each with its units, ejected
    Eject(Vec<(usize, Vec<String>)>),
    // a halving begun over `named`, `riders` riding; `how` the `attribute` line's word
    Halve {
        named: Vec<usize>,
        riders: Vec<usize>,
        how: &'static str,
    },
    // a red that names no unit: every change that ran filed as ONE repair, the batch ended (499 T48)
    Whole,
}

// THE DECIDER: the next call after `outs`, or the step's end.
pub(super) fn next(d: &Desc, outs: &[Outcome]) -> Action<Do, Fin> {
    let Some(last) = outs.last() else {
        return Action::Do(Do::Flaky);
    };
    match last {
        Outcome::Flaky(false) => Action::Do(Do::OwnRed),
        Outcome::Own(false) => Action::Do(Do::Fixup),
        Outcome::Flaky(true) | Outcome::Own(true) | Outcome::Fixup { owed: true, .. } => {
            Action::End(Fin::Done)
        }
        // red only in one-pass reds placed on its changes, before the batch's fix-up: read green, its changes kept (461 T165 (d)) - but
        // a red in no unit is one repair inside a halving too (499 T48): its halves would be red in no unit again, down to one change
        Outcome::Fixup { held, .. } if d.halving && !d.unnamed => {
            Action::End(Fin::Record(!d.spent && *held))
        }
        Outcome::Fixup { verdict, .. } => Action::End(placed(verdict, d)),
    }
}

// What the record's verdict on the set `d` describes asks: the placed ones ejected, the candidates a red unit names halved with the
// others riding (461 T78), a red in no unit one repair (499 T48), else every change that ran halved.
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

// THE STEP: the red attempt `out` of batch `id` over `todo` in `tree`, a `halving` under way or not and `fix` the batch's fix-up: its
// end, which the batch's run carries out (`sets.rs`), `out` narrowed where a re-run passed some of its suites.
//
// # Errors
//
// A call's own.
pub(super) fn red(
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
