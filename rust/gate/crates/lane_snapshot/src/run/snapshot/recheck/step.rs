// The order in which a red is checked again on `staging`'s tip ([`super`]). [`next`] decides each call from the description and the
// outcomes so far, so it is tested with no git; [`super::act`] makes the call.
//
// 1. Nothing is checked where no run over a few crates answers the red, `staging` has no tip, that tip is a snapshot of the batch
//    (the one it first froze or the one it now runs), or the batch has checked at that tip already.
// 2. The tip is checked out. Where that fails, HEAD is put back and nothing is dropped.
// 3. The one run is made over the crates as the tip has them, and the tree is put back. There is no run where a path has no crate
//    there, or where a `cover` run does not answer the red's `test` units.
// 4. Where it ran, its line is written, and the repair is dropped where it was green.

use crate::run::seam::Action;

// What is read before the first call.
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
    // the tree's HEAD, to be put back
    pub back: String,
}

// The crates the red's paths are in on the tip, and whether a `cover` run answers its `test` units there.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(in crate::run) struct OnTip {
    pub crates: Option<Vec<String>>,
    pub cover: bool,
}

// The calls.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(in crate::run) enum Do {
    // the tip checked out and the red's paths read on it
    Tip(String),
    Run { step: String, crates: Vec<String> },
    // HEAD is put back; where the tip was `checked` out, what a run wrote in the tree is discarded first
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

// The next call after `outs`, or the end: whether the repair is dropped.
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
