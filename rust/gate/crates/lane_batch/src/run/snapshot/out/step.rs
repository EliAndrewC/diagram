// THE HOLD-OUT'S SEAM (feature 491 T11; plan D1, D6): the candidate made again without the held changes ([`super`]'s doc), as
// [`crate::run::seam`]'s loop - the chain [`Desc`], the decider [`next`], the actor [`super::act`]. Each commit of the chain in order:
//
// 1. a commit whose change is held is passed by, and so is a merge that brings one, named as built on it; any other is picked, a
//    merge as what it changes against its first parent (497 T62);
// 2. a pick that stops is read by whose commit it is: the batch's fix-up is taken hunk by hunk, dropped where it cannot be; a revert of an
//    earlier ejection is passed by where its change left with the held ones, else made again, the hold-out's error where it cannot be;
//    any other commit is BUILT ON the held changes and leaves with them;
// 3. the fix-up whose change touches what a held change made (`bare`) is never picked whole: it is taken hunk by hunk at once, those
//    paths left out (499 T59, `super::rests`).
//
// The chain is replayed over the outcomes at each call, so the decider keeps no state of its own.

use super::HeldOut;
use crate::run::seam::Action;

// A commit of the candidate's chain: its sha, the change it is (or a copy of), and whether it is held: its change is, or it is a merge
// that brings a held one, or it touches what a held one made (`super::rests`).
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub(in crate::run) struct Link {
    pub sha: String,
    pub from: String,
    pub held: bool,
    // the batch's fix-up whose change touches what a held change made: taken hunk by hunk, never picked whole (499 T59)
    pub bare: bool,
}

// THE DESCRIPTION the reader reads before the first pick: the chain from that pick on.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub(in crate::run) struct Desc {
    pub chain: Vec<Link>,
    pub held: Vec<String>,
}

// What the actor does, one call each.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(in crate::run) enum Do {
    Pick(String),
    // the fix-up's hunks that apply
    Hunks(String),
    // the change reverted alone
    Revert(String),
}

// Whose commit a stopped pick is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(in crate::run) enum Stopped {
    Fix,
    // the batch's revert of this change
    Revert(String),
    Change,
}

// What each call returned: a copy's sha, or what stopped.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(in crate::run) enum Outcome {
    Picked(String),
    Stopped(Stopped),
    Hunks(Option<String>),
    Reverted(bool),
}

// What the hold-out made, with each commit picked and its copy (468 T170).
#[derive(Debug, Default, PartialEq, Eq)]
pub(in crate::run) struct Made {
    pub out: HeldOut,
    pub picked: Vec<[String; 2]>,
}

// THE DECIDER: the next call after `outs`, or what was made; an error naming the change whose revert cannot be made again.
pub(in crate::run) fn next(d: &Desc, outs: &[Outcome]) -> Action<Do, Result<Made, String>> {
    let mut outs = outs.iter();
    let mut made = Made::default();
    for c in &d.chain {
        if c.held {
            if !d.held.contains(&c.from) {
                made.out.built_on.push(c.from.clone());
            }
            continue;
        }
        // the bare fix-up asks no pick: it is read as stopped
        let stopped = if c.bare {
            &Stopped::Fix
        } else {
            match outs.next() {
                Some(Outcome::Stopped(s)) => s,
                Some(Outcome::Picked(copy)) => {
                    made.picked.push([c.sha.clone(), copy.clone()]);
                    continue;
                }
                _ => return Action::Do(Do::Pick(c.sha.clone())),
            }
        };
        match stopped {
            Stopped::Fix => match outs.next() {
                Some(Outcome::Hunks(Some(copy))) => made.picked.push([c.sha.clone(), copy.clone()]),
                Some(_) => made.out.dropped = true,
                None => return Action::Do(Do::Hunks(c.sha.clone())),
            },
            Stopped::Revert(change) => {
                if d.held.contains(change) || made.out.built_on.contains(change) {
                    continue;
                }
                match outs.next() {
                    Some(Outcome::Reverted(false)) => return Action::End(Err(change.clone())),
                    Some(_) => {}
                    None => return Action::Do(Do::Revert(change.clone())),
                }
            }
            Stopped::Change => made.out.built_on.push(c.from.clone()),
        }
    }
    Action::End(Ok(made))
}

#[cfg(test)]
mod tests;
