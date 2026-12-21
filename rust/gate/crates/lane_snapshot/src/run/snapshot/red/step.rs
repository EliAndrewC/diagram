// THE RED STEP'S SEAM (feature 491 T03; plan D1, D6, `plan/m1-runner-run.md`'s "The seam"): what the snapshot batch's run
// ([`super::super::run`]) does with a red attempt, as [`crate::run::seam`]'s loop - the reader's [`Desc`], the decider
// [`next`], the actor [`act`] - in place of the run's inline chain. The order is the run's own, unchanged:
//
// 1. the hooks-only red's re-run (`flaky::alone`, 468 T14): green, the candidate runs again;
// 2. a red the fix-up's own delta holds (`Fix::own_red`, 461 T156): the fix-up dropped, the candidate formed again without it
//    (`candidate::reform`), its review voided, and run again;
// 3. a red staging's tip no longer has (`recheck::dropped`, 465 T20) - but not where the fix-up was owed while the gate ran (468
//    T18): its line ends the batch;
// 4. the fix-up asked (`fixup::owed`, 461 T120): the run ends, the batch open;
// 5. a red the fix-up fixed (`fixup::fixed::unblamed`, 468 T119): its line ends the batch, no change blamed;
// 6. a red staging's tip no longer has, asked again (489 T77: a run only where `staging` moved since step 3's, `recheck`'s own rule);
//    else the red placed on changes ejected (`red::placed`); else a red review's changes first (464 T32, `review::first_out`); else
//    a red on content no change of the batch wrote ends it where `develop` is past its snapshot (497 T84, `unowned::foreign`); else
//    the bisection ([`super::bisect`]), which asks `staging`'s tip once more at its end - but a red that names NO UNIT (cargo's
//    workspace load, a preflight's refusal) is never split: ONE repair on the whole candidate ([`super::whole`], 499 T34) ends it.
//
// The bisection's own readings are decided here too: what a prefix's landing says of it ([`prefix`]) and what the first red prefix
// comes to ([`found`]).

use super::super::super::fixup::{self, Fix};
use super::super::super::unowned::foreign;
use super::super::super::{flaky, Attempt, HandIn, Lane, Redden};
use super::super::{recheck, review};
use super::{bisect, placed, reform, whole, Out, Snap};
use crate::attribute::Verdict;
use crate::run::seam::{drive, Action};

// The changes a red is placed on, each by its index among the set with its units.
pub(in crate::run) type On = Vec<(usize, Vec<String>)>;

// THE DESCRIPTION the reader reads before the step: whether the fix-up was owed while the gate ran (468 T18, `fixup::early_at`), and
// whether the red names no unit (499 T34). What the red is placed on is read after the calls that narrow it (the re-run, the
// fix-up's), as their outcomes.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub(in crate::run) struct Desc {
    pub early: bool,
    pub unnamed: bool,
}

// Where a red stands once read: the record's placement (`Verdict::Placed`), none where it places it on no change or several, and
// a red review's changes (464 T32, `review::first_out`).
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub(in crate::run) struct Placement {
    pub placed: Option<On>,
    pub review: On,
}

// What the actor does, one call each.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(in crate::run) enum Do {
    Flaky,
    OwnRed,
    // the candidate formed again without the dropped fix-up `commit`, its review voided
    Reform(String),
    Recheck,
    Fixup,
    Unblamed,
    Eject(On),
    // a red on content no change of the batch wrote, `develop` past its snapshot (497 T84)
    Foreign,
    // ONE repair on the whole candidate: a red that names no unit (499 T34)
    Whole,
    Bisect,
}

// What each call returned.
#[derive(Debug, PartialEq)]
pub(in crate::run) enum Outcome {
    // the re-run green
    Flaky(bool),
    // the fix-up commit dropped for its own red
    Own(Option<String>),
    Reformed,
    // the line of a red staging's tip no longer has
    Recheck(Option<String>),
    // the fix-up asked, and the red as it then stands
    Fixup { owed: bool, at: Placement },
    // the line of a red the fix-up fixed
    Unblamed(Option<String>),
    // the line of a red no bisection can place, its batch to re-form
    Foreign(Option<String>),
    // the batch's end line of the one repair a red that names no unit files
    Whole(String),
    Out(Out),
}

// How the step ends, as the run reads it.
#[derive(Debug, PartialEq)]
pub(in crate::run) enum Fin {
    // the candidate run again
    Again,
    // the run ends, the batch open for its fix-up
    Wait,
    // the batch ends with this line
    Said(String),
    // the ejection's or the bisection's reading
    Out(Out),
}

// THE DECIDER: the next call after `outs`, or the step's end (the module's doc, steps 1 to 6).
pub(in crate::run) fn next(desc: &Desc, outs: &[Outcome]) -> Action<Do, Fin> {
    let Some(last) = outs.last() else {
        return Action::Do(Do::Flaky);
    };
    match last {
        Outcome::Flaky(true) | Outcome::Reformed => Action::End(Fin::Again),
        Outcome::Flaky(false) => Action::Do(Do::OwnRed),
        Outcome::Own(Some(commit)) => Action::Do(Do::Reform(commit.clone())),
        Outcome::Own(None) if desc.early => Action::Do(Do::Fixup),
        Outcome::Own(None) | Outcome::Unblamed(None) => Action::Do(Do::Recheck),
        Outcome::Recheck(Some(line))
        | Outcome::Unblamed(Some(line))
        | Outcome::Foreign(Some(line))
        | Outcome::Whole(line) => Action::End(Fin::Said(line.clone())),
        // 499 T34: a halving cannot find a fault no change holds alone, and a red that names no unit names no change
        Outcome::Foreign(None) if desc.unnamed => Action::Do(Do::Whole),
        Outcome::Foreign(None) => Action::Do(Do::Bisect),
        // step 6's re-check, asked after the fix-up's reading
        Outcome::Recheck(None) if outs.contains(&Outcome::Unblamed(None)) => {
            Action::Do(ejection(placement(outs)))
        }
        Outcome::Recheck(None) => Action::Do(Do::Fixup),
        Outcome::Fixup { owed: true, .. } => Action::End(Fin::Wait),
        Outcome::Fixup { owed: false, .. } => Action::Do(Do::Unblamed),
        Outcome::Out(out) => Action::End(Fin::Out(out.clone())),
    }
}

// The red as the fix-up's call left it: none where no such call ran (it always runs before the ejection).
fn placement(outs: &[Outcome]) -> Placement {
    outs.iter()
        .rev()
        .find_map(|o| match o {
            Outcome::Fixup { at, .. } => Some(at.clone()),
            _ => None,
        })
        .unwrap_or_default()
}

// Step 6: the placed changes ejected; else a red review's first; else the red on no change's content asked, ahead of the bisection.
fn ejection(at: Placement) -> Do {
    match at.placed {
        Some(on) => Do::Eject(on),
        None if !at.review.is_empty() => Do::Eject(at.review),
        None => Do::Foreign,
    }
}

// THE READER of a red's placement (`r` as a call left it).
fn placement_of(r: &Redden) -> Placement {
    Placement {
        placed: match &r.verdict {
            Verdict::Placed(on) => Some(on.clone()),
            _ => None,
        },
        review: review::first_out(r),
    }
}

// The batch's state the red step reads and moves: the fix-up, and the count of its runs.
pub(in crate::run) struct Run<'a> {
    pub fix: &'a mut Fix,
    pub runs: &'a mut usize,
}

// THE STEP: the red `r` of the set `set` read by [`next`], each call made by [`act`].
//
// # Errors
//
// A call's own.
pub(in crate::run) fn red(
    l: &Lane,
    s: &Snap,
    set: &[&HandIn],
    mut r: Redden,
    run: Run,
) -> Result<Fin, String> {
    let desc = Desc {
        early: fixup::early_at(l.common, s.id, r.n, &r.attempt).is_some(),
        unnamed: r.units.is_empty(),
    };
    let Run { fix, runs } = run;
    drive(&desc, next, |a| act(l, s, set, &mut r, (fix, runs), a))
}

// THE ACTOR: one call, its outcome; no `if` over the repository's state.
pub(super) fn act(
    l: &Lane,
    s: &Snap,
    set: &[&HandIn],
    r: &mut Redden,
    (fix, runs): (&mut Fix, &mut usize),
    a: Do,
) -> Result<Outcome, String> {
    Ok(match a {
        Do::Flaky => Outcome::Flaky(flaky::alone(l, s.id, s.tree, set, r)?),
        Do::OwnRed => Outcome::Own(fix.own_red(l, s.id, &r.own)?),
        Do::Reform(commit) => {
            reform(l, s.id, s.tree, s.d)?;
            review::dropped(l, s.id, Some(&commit))?;
            Outcome::Reformed
        }
        Do::Recheck => Outcome::Recheck(recheck::dropped(l, s.id, s.d, s.tree, set, r)?),
        Do::Fixup => {
            let owed = fixup::owed(l, s.id, s.tree, set, r, false, fix)?;
            Outcome::Fixup {
                owed,
                at: placement_of(r),
            }
        }
        Do::Unblamed => {
            Outcome::Unblamed(fixup::fixed::unblamed(l, s.id, s.d, &r.units, &r.attempt))
        }
        Do::Eject(on) => Outcome::Out(placed(l, s, set, r, &on, "red")?),
        Do::Foreign => Outcome::Foreign(foreign::ended(l, (s.id, s.d), s.tree, r)?),
        Do::Whole => Outcome::Whole(whole(l, s, set, r)?),
        Do::Bisect => Outcome::Out(bisect(l, s, set, r, fix.commit.as_deref(), runs)?),
    })
}

// WHAT A PREFIX'S LANDING SAYS OF IT (the bisection's reading, 464 T12, T88, 461 T117, 468 T119).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(in crate::run) enum Prefix {
    // pushed: its changes landed, a green prefix
    Landed,
    // a green prefix: a green gate whose push failed, or refused only on the ledger row before the push
    Green,
    // red in these units: a red prefix unless the fix-up fixed them all
    Red(Vec<String>),
    // the tree's gate lock refused it, its holder waited out: the prefix gated in the same tree, never pushed
    Gate,
    // a first-pass hold or refusal, which says nothing of the red sought: the prefix brought again and gated alone, never pushed
    Alone,
    // refused on rows naming no change, the whole set's red on content none wrote and `develop` past the snapshot (497 T84): the
    // batch's end line
    Over(String),
}

// The reading of a prefix's landing `a`.
pub(in crate::run) fn prefix(a: &Attempt) -> Prefix {
    match a {
        Attempt::Pushed => Prefix::Landed,
        Attempt::PushFailed { .. } | Attempt::Again => Prefix::Green,
        Attempt::Red(r) => Prefix::Red(r.units.clone()),
        Attempt::Waited => Prefix::Gate,
        Attempt::Unowned(Some(line)) => Prefix::Over(line.clone()),
        Attempt::Held { .. } | Attempt::Refused(..) | Attempt::Unowned(None) => Prefix::Alone,
    }
}

// Whether a prefix is landed (`make land`, pushed when green) or gated alone (`make done`, never pushed): alone where it lies
// inside a span (an ejected commit and its revert) or holds no change not yet landed.
pub(in crate::run) fn lands(inside_span: bool, set_empty: bool) -> bool {
    !inside_span && !set_empty
}

// WHAT THE FIRST RED PREFIX COMES TO (the bisection's end, 477 T30).
#[derive(Debug, PartialEq, Eq)]
pub(in crate::run) enum Found {
    // a merge that took main: one `integrate` entry `why` `main`
    Merge,
    // a commit no change of the batch still to land names (an earlier ejection, a revert): the batch ends with what landed
    Cannot,
    // the change ejected
    Eject,
}

// The reading of the first red prefix past the base (`origin/main` gated alone first where it is the first change's, [`super::bisect`]):
// `merge` its last commit a merge; `change` a change of the set not landed names it.
pub(in crate::run) fn found(merge: bool, change: bool) -> Found {
    if merge {
        Found::Merge
    } else if change {
        Found::Eject
    } else {
        Found::Cannot
    }
}

#[cfg(test)]
mod tests;
