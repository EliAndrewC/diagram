// THE CARRIED BATCH'S RED BEHIND THE SEAM (feature 491 T06; plan D1, D6): what a batch's run does with a red attempt, as [`super::seam`]'s
// loop, in the order `flaky::red` and `Run::red` had inline, unchanged: the hooks-only red's re-run (461 T125), the fix-up's own red
// (461 T156), the fix-up asked (461 T120); then, what is still red: told to a halving under way (461 T24), the changes it is placed
// on ejected (461 T15), or a halving begun over its candidates (461 T78) or over every change that ran.

use std::path::Path;

use super::seam::{drive, Action};
use super::{fixup, flaky, HandIn, Lane, Redden, Run};
use crate::attribute::Verdict;

// THE DESCRIPTION the reader reads before the step: a halving under way, the batch's one fix-up spent, and how many changes ran.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub(super) struct Desc {
    pub halving: bool,
    pub spent: bool,
    pub changes: usize,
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
        // red only in one-pass reds placed on its changes, before the batch's fix-up: read green, its changes kept (461 T165 (d))
        Outcome::Fixup { held, .. } if d.halving => Action::End(Fin::Record(!d.spent && *held)),
        Outcome::Fixup { verdict, .. } => Action::End(placed(verdict, d.changes)),
    }
}

// What the record's verdict on a set of `changes` changes asks: the placed ones ejected, the candidates a red unit names halved with
// the others riding (461 T78), else every change that ran halved.
fn placed(verdict: &Verdict, changes: usize) -> Fin {
    let all = 0..changes;
    let (named, how) = match verdict {
        Verdict::Placed(on) => return Fin::Eject(on.clone()),
        Verdict::Candidates(c) => (c.clone(), "candidates"),
        Verdict::Unplaced => (all.clone().collect(), "none"),
    };
    let riders = all.filter(|i| !named.contains(i)).collect();
    Fin::Halve { named, riders, how }
}

// THE STEP: the red attempt `out` of batch `id` over `todo` in `tree`, from `run_batch`'s one call, its end carried out by `b`.
//
// # Errors
//
// A call's own, or the ejection's.
pub(super) fn red(
    l: &Lane,
    id: &str,
    tree: &Path,
    todo: &[&HandIn],
    mut out: Redden,
    b: &mut Run,
) -> Result<(), String> {
    let desc = Desc {
        halving: b.halving.is_some(),
        spent: b.fix.spent,
        changes: todo.len(),
    };
    let halving = desc.halving;
    let fix = &mut b.fix;
    let end = drive(&desc, next, |a| {
        Ok(match a {
            Do::Flaky => Outcome::Flaky(flaky::alone(l, id, tree, todo, &mut out)?),
            Do::OwnRed => Outcome::Own(fix.own_red(l, id, &out.own)?.is_some()),
            Do::Fixup => Outcome::Fixup {
                owed: fixup::owed(l, id, tree, todo, &mut out, halving, fix)?,
                verdict: out.verdict.clone(),
                held: fixup::held(&out),
            },
        })
    })?;
    b.red(l, id, tree, todo, (out, end))
}

#[cfg(test)]
mod tests;
