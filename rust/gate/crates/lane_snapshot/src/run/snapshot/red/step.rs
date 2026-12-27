// What the snapshot batch's run ([`super::super::run`]) does with a red attempt, as [`crate::run::seam`]'s loop of the reader's
// [`Desc`], the decider [`next`] and the actor [`act`]. In order:
//
// 1. The suites of a red in hooks alone are run again (`flaky::alone`): green, the candidate runs again.
// 2. A red that the fix-up's own change holds (`Fix::own_red`): the fix-up is dropped, the candidate formed again without it
//    (`candidate::reform`), its review voided, and the candidate run again.
// 3. A red that `staging`'s tip no longer has (`recheck::dropped`): its line ends the batch. This is not asked where the fix-up was
//    owed while the gate ran.
// 4. The fix-up is asked for (`fixup::owed`): the run ends, the batch open.
// 5. A red that the fix-up fixed (`fixup::fixed::unblamed`): its line ends the batch, no change blamed.
// 6. Else the first of these that applies:
//    - a red that `staging`'s tip no longer has by now, asked only where the batch has made no re-check at the tip `staging` has
//      now (`recheck`'s own rule);
//    - a red placed on changes: they are ejected (`red::placed`). Where a run of crates or hook suites answers any of its units,
//      `origin/main` alone is asked first (`red::base`), for each change apart: the units the base is red in too are taken off, the
//      changes left with a unit are ejected, and where none is left the batch ends with main's repair, no change blamed. Each change
//      about to be ejected is then asked of the prefix just before it (`red::bisect::ahead`): a unit red there too is taken off it,
//      an earlier change having brought it, and where that leaves none to eject the bisection finds that earlier one;
//    - a red review's changes: they are ejected first (`review::first_out`);
//    - a red on content that no change of the batch wrote ends it, where `develop` is past its snapshot (`unowned::foreign`);
//    - a red that names no unit (cargo could not load the workspace, a preflight refused) is never split: one repair on the whole
//      candidate ends the batch ([`super::whole`]);
//    - the bisection ([`super::bisect`]), which asks `staging`'s tip once more at its end.
//
// The bisection's own readings are decided here too: what a prefix's landing says of it ([`prefix`]) and what the first red prefix
// comes to ([`found`]).

use std::path::Path;

use super::super::super::fixup::{self, Fix};
use super::super::super::unowned::foreign;
use super::super::super::{flaky, Attempt, HandIn, Lane, Redden};
use super::super::{recheck, review};
use super::bisect::ahead;
use super::{base, bisect, placed, reform, whole, Out, Snap, ASKS};
use crate::attribute::Verdict;
use crate::run::seam::{drive, Action};

// The changes a red is placed on, each by its index among the set with its units.
pub(in crate::run) type On = Vec<(usize, Vec<String>)>;

// What the reader reads before the step: whether the fix-up was owed while the gate ran (`fixup::early_at`), and whether the red
// names no unit. What the red is placed on is read after the calls that narrow it (the re-run, the fix-up's), as their outcomes.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub(in crate::run) struct Desc {
    pub early: bool,
    pub unnamed: bool,
}

// Where a red stands once read: the record's placement (`Verdict::Placed`), none where it places it on no change or several, and a
// red review's changes (`review::first_out`). `asks` says whether a run of crates or suites answers any placed unit.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub(in crate::run) struct Placement {
    pub placed: Option<On>,
    pub asks: bool,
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
    // the tree brought to `origin/main`
    Base,
    // the base at `main` asked for the `units` placed on one change
    Ask { main: String, units: Vec<String> },
    // the prefix just before the change `on`, and the one that ends with it, asked for the `units` left on it
    Before { on: usize, units: Vec<String> },
    // main's repair over `units`, the base red in every placed unit
    Main { main: String, units: Vec<String> },
    Eject(On),
    // a red on content no change of the batch wrote, `develop` past its snapshot
    Foreign,
    // one repair on the whole candidate: a red that names no unit
    Whole,
    Bisect,
}

// What each call returned.
#[derive(Debug, Clone, PartialEq)]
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
    // `origin/main`'s tip
    Base(String),
    // the units of the change asked of that the base is red in too
    Asked(Vec<String>),
    // the units of the change asked of that the prefix before it is red in too, or the one that ends with it is not
    Stood(Vec<String>),
    // the batch's end line of main's repair
    Main(String),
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
        | Outcome::Main(line)
        | Outcome::Whole(line) => Action::End(Fin::Said(line.clone())),
        Outcome::Base(_) | Outcome::Asked(_) | Outcome::Stood(_) => Action::Do(charged(outs)),
        // a search by halves cannot find a fault that no change holds alone, and a red that names no unit points at no change
        Outcome::Foreign(None) if desc.unnamed => Action::Do(Do::Whole),
        Outcome::Foreign(None) => Action::Do(Do::Bisect),
        // step 6's re-check, asked after the fix-up's reading
        Outcome::Recheck(None) if outs.contains(&Outcome::Unblamed(None)) => {
            Action::Do(ejection(outs))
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
fn ejection(outs: &[Outcome]) -> Do {
    let at = placement(outs);
    match at.placed {
        Some(_) if at.asks => Do::Base,
        Some(_) => charged(outs),
        None if !at.review.is_empty() => Do::Eject(at.review),
        None => Do::Foreign,
    }
}

// The next call over the changes the red is placed on: `origin/main` asked of each in turn where a run answers any of their units, with
// main's repair where it is red in them all; then the prefix before each change left. What is left after that is ejected. Where
// nothing is, an earlier change brought the whole red, and the bisection finds it.
fn charged(outs: &[Outcome]) -> Do {
    let at = placement(outs);
    let mut on = at.placed.unwrap_or_default();
    let mut main = String::new();
    let (mut had, mut stood) = (Vec::new(), Vec::new());
    for o in outs {
        match o {
            Outcome::Base(tip) => main.clone_from(tip),
            Outcome::Asked(units) => had.push(units),
            Outcome::Stood(units) => stood.push(units),
            _ => {}
        }
    }
    if at.asks {
        if let Some((_, units)) = on.get(had.len()) {
            let units = units.clone();
            return Do::Ask { main, units };
        }
        on = less(&on, &had);
        if on.is_empty() {
            let units = had.into_iter().flatten().cloned().collect();
            return Do::Main { main, units };
        }
    }
    if let Some((i, units)) = on.get(stood.len()) {
        let (on, units) = (*i, units.clone());
        return Do::Before { on, units };
    }
    let left = less(&on, &stood);
    if left.is_empty() {
        return Do::Bisect;
    }
    Do::Eject(left)
}

// `on`, each change without the units taken `off` it, and no change left without a unit.
fn less(on: &On, off: &[&Vec<String>]) -> On {
    let left = |((i, units), off): (&(usize, Vec<String>), &&Vec<String>)| {
        let left = units.iter().filter(|u| !off.contains(u));
        let units: Vec<String> = left.cloned().collect();
        (!units.is_empty()).then_some((*i, units))
    };
    on.iter().zip(off).filter_map(left).collect()
}

// THE READER of a red's placement (`r` as a call left it), its crates looked for in `tree`.
fn placement_of(r: &Redden, tree: &Path) -> Placement {
    let placed = match &r.verdict {
        Verdict::Placed(on) => Some(on.clone()),
        _ => None,
    };
    let asked = |(_, units): &(usize, Vec<String>)| !base::answered(r, units, tree).is_empty();
    Placement {
        asks: placed.iter().flatten().any(asked),
        placed,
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
                at: placement_of(r, s.tree),
            }
        }
        Do::Unblamed => {
            Outcome::Unblamed(fixup::fixed::unblamed(l, s.id, s.d, &r.units, &r.attempt))
        }
        Do::Base => Outcome::Base(base::brought(l, s)?),
        Do::Ask { main, units } => {
            Outcome::Asked(base::asked(l, s, set, r, (&main, &units), runs)?)
        }
        Do::Before { on, units } => {
            let fix = fix.commit.as_deref();
            Outcome::Stood(ahead::stands(l, s, set, r, (on, &units), fix, runs)?)
        }
        Do::Main { main, units } => Outcome::Main(base::filed(l, s, set, r, (&main, &units))?),
        Do::Eject(on) => Outcome::Out(placed(l, s, set, r, &on, "red")?),
        Do::Foreign => Outcome::Foreign(foreign::ended(l, (s.id, s.d), s.tree, r)?),
        Do::Whole => Outcome::Whole(whole(l, s, set, r, &ASKS)?),
        Do::Bisect => Outcome::Out(bisect(l, s, set, r, fix.commit.as_deref(), runs)?),
    })
}

// What a prefix's landing says of it, as the bisection reads it.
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
    // refused on rows naming no change, the whole set's red on content none wrote and `develop` past the snapshot: the batch's end
    // line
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

// What the first red prefix comes to, at the bisection's end.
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
