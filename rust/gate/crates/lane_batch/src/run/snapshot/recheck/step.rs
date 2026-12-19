// THE RE-CHECK'S SEAM (feature 491 T04; plan D1, D6): what a red asks of `staging`'s tip ([`super`]'s doc), as
// [`crate::run::seam`]'s loop - the reader's [`Desc`], the decider [`next`], the actor [`super::act`]. The order is the run's own:
//
// 1. no re-check where no crate-scoped run answers the red, `staging` has no tip, that tip is the snapshot (the batch's frozen one or
//    the one it now runs: it holds nothing newer), or the batch re-checked at that tip already;
// 2. the tip checked out; a checkout that fails puts HEAD back and drops nothing;
// 3. the one run over the crates as the tip has them - none where a path has no crate there, or where a `cover` run does not answer
//    the red's `test` units there (465 T23) - and the tree put back;
// 4. where it ran, its line, and the repair dropped where it was green.

use crate::run::seam::Action;

// THE DESCRIPTION the reader reads before the step.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub(in crate::run) struct Desc {
    // the one run's step and paths ([`super::checkable`])
    pub check: Option<(String, Vec<String>)>,
    // `staging`'s tip
    pub tip: Option<String>,
    // the snapshot the batch runs and the one it first froze
    pub snapshots: [String; 2],
    // the batch re-checked at `tip` already
    pub done: bool,
    // the tree's HEAD, put back
    pub back: String,
}

// The crates the red's paths are in on the tip, and whether a `cover` run answers its `test` units there.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(in crate::run) struct OnTip {
    pub crates: Option<Vec<String>>,
    pub cover: bool,
}

// What the actor does, one call each.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(in crate::run) enum Do {
    // the tip checked out and the red's paths read on it
    Tip(String),
    Run { step: String, crates: Vec<String> },
    // HEAD put back, what a run wrote in the tree discarded first where one was `checked` out
    Back { checked: bool },
    Line { code: i32, crates: Vec<String> },
}

// What each call returned.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(in crate::run) enum Outcome {
    // none where the checkout failed
    Tip(Option<OnTip>),
    Ran { code: i32, crates: Vec<String> },
    Back,
    Line { code: i32 },
}

// THE DECIDER: the next call after `outs`, or the step's end: whether the repair is dropped.
pub(in crate::run) fn next(d: &Desc, outs: &[Outcome]) -> Action<Do, bool> {
    let Some((step, tip)) = asks(d) else {
        return Action::End(false);
    };
    match outs.last() {
        None => Action::Do(Do::Tip(tip.to_owned())),
        Some(Outcome::Tip(None)) => Action::Do(Do::Back { checked: false }),
        Some(Outcome::Tip(Some(on))) => Action::Do(run(step, on)),
        Some(Outcome::Ran { .. }) => Action::Do(Do::Back { checked: true }),
        Some(Outcome::Back) => line(outs),
        Some(Outcome::Line { code }) => Action::End(*code == 0),
    }
}

// The run's step and the tip it is over, where a re-check is asked (1).
fn asks(d: &Desc) -> Option<(&str, &str)> {
    let (step, _) = d.check.as_ref()?;
    let tip = d.tip.as_ref()?;
    (!d.done && !d.snapshots.contains(tip)).then_some((step, tip))
}

// The run over the crates the tip has (3), else the tree put back.
fn run(step: &str, on: &OnTip) -> Do {
    match &on.crates {
        Some(crates) if !crates.is_empty() && (step != "cover" || on.cover) => Do::Run {
            step: step.to_owned(),
            crates: crates.clone(),
        },
        _ => Do::Back { checked: true },
    }
}

// The run's line once the tree is back (4); no run, nothing dropped.
fn line(outs: &[Outcome]) -> Action<Do, bool> {
    let ran = outs.iter().find_map(|o| match o {
        Outcome::Ran { code, crates } => Some((*code, crates.clone())),
        _ => None,
    });
    ran.map_or(Action::End(false), |(code, crates)| {
        Action::Do(Do::Line { code, crates })
    })
}

#[cfg(test)]
mod tests;
