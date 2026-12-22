// THE CANDIDATE FORMED AGAIN, ITS SEAM (feature 491 T18; plan D1): [`super::reform`]'s rules as [`crate::run::seam`]'s loop - the
// batch's `revert` lines read into [`Desc`], the decider [`next`], the actor [`super::act`]:
//
// 1. the tree cleaned and checked out at the cut, an error where it cannot be;
// 2. each `revert` line whose change the cut holds, in the log's order: its `commits` picked by `land`'s `pick_copy`, each in turn;
//    one that stops (or none to pick) puts the tree back where the line found it and reverts the change alone, an error where that
//    cannot be made either (the ejected code would return);
// 3. nothing taken again and nothing held out: the ref deleted; else moved to the tree's HEAD, an error where it cannot be, and the
//    batch's held changes held out again.
//
// The calls are replayed over the outcomes at each ask, so the decider keeps no state of its own.

use l7r_gate_land_base::branches::short;

use crate::run::seam::Action;

// One `revert` line of the batch's ref: the change it reverted, the commits that made its revert, and whether the cut holds the change.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub(in crate::run) struct Retake {
    pub change: String,
    pub commits: Vec<String>,
    pub held: bool,
}

// THE DESCRIPTION: the batch, its cut, its ref's `revert` lines, and whether its hold-outs took anything off the candidate.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub(in crate::run) struct Desc {
    pub id: String,
    pub d: String,
    pub lines: Vec<Retake>,
    pub held: bool,
}

// What the actor does, one call each.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(in crate::run) enum Do {
    // the tree cleaned and checked out at the cut
    Cut,
    // the tree's HEAD read
    Head,
    // a commit picked by `pick_copy`
    Copy(String),
    // the tree cleaned and put back at this commit
    Back(String),
    // the change reverted alone, its record put back
    Revert(String),
    Clean,
    // the batch's ref deleted
    Delete,
    // the batch's ref moved to the tree's HEAD
    Move,
    // the batch's held changes held out again
    HoldAgain,
}

// What a call returned: whether it ended clean, or the HEAD read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(in crate::run) enum Outcome {
    Done(bool),
    Head(String),
}

// THE DECIDER: the next call after `outs`, or the candidate formed (an error naming what could not be made).
pub(in crate::run) fn next(d: &Desc, outs: &[Outcome]) -> Action<Do, Result<(), String>> {
    let mut at = outs.iter().cloned();
    let mut ask = |a: Do| at.next().ok_or(a);
    match formed(d, &mut ask) {
        Ok(end) => Action::End(end),
        Err(a) => Action::Do(a),
    }
}

// The module's doc as calls asked in order: `ask` answers each made, and stops at the first not made yet.
fn formed(
    d: &Desc,
    ask: &mut impl FnMut(Do) -> Result<Outcome, Do>,
) -> Result<Result<(), String>, Do> {
    let id = &d.id;
    if !done(&ask(Do::Cut)?) {
        return Ok(Err(format!(
            "lane: batch {id}'s cut {} could not be checked out",
            short(&d.d)
        )));
    }
    let mut taken = false;
    for x in d.lines.iter().filter(|x| x.held) {
        if !retaken(x, ask)? {
            ask(Do::Clean)?;
            let (h, at) = (short(&x.change), short(&d.d));
            return Ok(Err(format!(
                "lane: batch {id}'s ejection of {h} cannot be made again at its cut {at}"
            )));
        }
        taken = true;
    }
    if !taken && !d.held {
        ask(Do::Delete)?;
        return Ok(Ok(()));
    }
    if !done(&ask(Do::Move)?) {
        let name = super::super::ref_of(id);
        return Ok(Err(format!(
            "lane: {name} could not be moved to the cut's candidate"
        )));
    }
    ask(Do::HoldAgain)?;
    Ok(Ok(()))
}

// One line's change taken out again: its commits picked, else the tree put back where the line found it and the change reverted alone.
fn retaken(x: &Retake, ask: &mut impl FnMut(Do) -> Result<Outcome, Do>) -> Result<bool, Do> {
    let at = match ask(Do::Head)? {
        Outcome::Head(at) => at,
        Outcome::Done(_) => String::new(),
    };
    let mut picked = !x.commits.is_empty();
    for c in &x.commits {
        picked = picked && done(&ask(Do::Copy(c.clone()))?);
    }
    if picked {
        return Ok(true);
    }
    ask(Do::Back(at))?;
    Ok(done(&ask(Do::Revert(x.change.clone()))?))
}

fn done(o: &Outcome) -> bool {
    *o == Outcome::Done(true)
}

#[cfg(test)]
mod tests;
