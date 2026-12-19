// THE GATED ATTEMPT'S READING (feature 491 T04; plan D1, D6): what a snapshot batch's candidate gated alone under its review
// ([`super::gated`]) and the gate run beside the review ([`super::beside_gate`]) come to, read from what the two `make`s returned - no
// file, git or `make` call of its own, so each is tested on an attempt's text held in memory.

use crate::attribute::{self, Change, Red, Verdict};
use crate::run::attempt::{stop_of, Stop};
use crate::run::{fixup, Redden};
use l7r_gate_reviews::reviews::tier_review::State;
use serde_json::Value;

use super::step::commit_of;

// The review's units, each with the index among the set of the change its finding names, where the set holds it.
pub(in crate::run) type Rides = Vec<(Option<usize>, String)>;

// Which of the gated attempt's two `make`s ended with no exit code (-1: it could not start, or was killed), the first pass first.
pub(in crate::run) fn no_exit(first: i32, done: i32) -> Option<&'static str> {
    match (first, done) {
        (-1, _) => Some("make land's first pass"),
        (_, -1) => Some("make done"),
        _ => None,
    }
}

// THE ATTEMPT'S EXIT, the first pass's `first` and the gate's `done`: the gate's where it is red, else the first pass's - THE
// BATCH'S OWN TIER-REVIEW ROW THE REVIEW'S (464 T113, T127): while batch `id`'s review is `red` (its state, not the row's text)
// its findings ride as the review's units, so the plan gate's row naming batch `id` is dropped from `reds`, whatever of its wording
// the first pass's cut left - never a refusal naming no change, which stopped lane-28, lane-31, lane-32 and lane-36 (2026-11-30) -
// and a first pass that row alone refused reads as clean, 0.
pub(in crate::run) fn code(
    red: bool,
    reds: &mut Vec<Red>,
    id: &str,
    (first, done): (i32, i32),
) -> i32 {
    let own = red && attribute::drop_own_review_row(reds, id);
    if done != 0 {
        done
    } else if own && !reds.iter().any(Red::is_row) {
        0
    } else {
        first
    }
}

// A gated attempt's reading: its units, those one fix-up pass fixes, the changes they are placed on, the fix-up's own and the stray
// ones, and the first pass's refusal.
#[derive(Debug, PartialEq, Eq)]
pub(in crate::run) struct Read {
    pub units: Vec<String>,
    pub one_pass: Vec<String>,
    pub verdict: Verdict,
    pub own: Vec<String>,
    pub stray: Verdict,
    pub refused: attribute::Refusal,
}

impl Read {
    // A green attempt's: nothing red, nothing refused.
    pub(in crate::run) fn green() -> Self {
        Self {
            units: Vec::new(),
            one_pass: Vec::new(),
            verdict: Verdict::Placed(Vec::new()),
            own: Vec::new(),
            stray: Verdict::Placed(Vec::new()),
            refused: attribute::Refusal::None,
        }
    }

    // The reds `reds` read against the set's `changes`, `own` the fix-up's own among them (`fixup::own`).
    pub(in crate::run) fn of(reds: &[Red], changes: &[Change], own: Vec<String>) -> Self {
        Self {
            units: reds.iter().map(|r| r.unit.clone()).collect(),
            one_pass: fixup::one_pass(reds),
            verdict: attribute::attribute(reds, changes),
            own,
            stray: fixup::stray(reds, changes),
            refused: attribute::refusal(reds, changes),
        }
    }

    // With the review's units `rides`: each one pass's (T120's fix-up answers it), and placed on the change its finding names.
    pub(in crate::run) fn with(mut self, rides: &Rides) -> Self {
        let units = || rides.iter().map(|(_, u)| u.clone());
        self.units.extend(units());
        self.one_pass.extend(units());
        place(&mut self.verdict, rides);
        self
    }
}

// The review's units placed on the changes their findings name, beside the gate's.
fn place(verdict: &mut Verdict, rides: &Rides) {
    match verdict {
        Verdict::Placed(on) => ride(on, rides),
        Verdict::Candidates(c) => {
            c.extend(rides.iter().filter_map(|(i, _)| *i));
            c.sort_unstable();
            c.dedup();
        }
        Verdict::Unplaced => {}
    }
}

// Each unit of `rides` the set holds a change for, added to that change's among `on`, in the changes' order.
fn ride(on: &mut Vec<(usize, Vec<String>)>, rides: &Rides) {
    for (i, unit) in rides.iter().filter_map(|(i, u)| Some(((*i)?, u))) {
        match on.iter_mut().find(|(j, _)| *j == i) {
            Some((_, its)) => its.push(unit.clone()),
            None => on.push((i, vec![unit.clone()])),
        }
    }
    on.sort_by_key(|(i, _)| *i);
}

// Each open finding of batch `id`'s `red` review as its unit, with the index of the change it names among the set's `commits`.
pub(in crate::run) fn placements(
    findings: &[Value],
    id: &str,
    red: &State,
    commits: &[&str],
) -> Rides {
    let State::Red(open) = red else {
        return Vec::new();
    };
    open.iter()
        .map(|(fid, class)| {
            let commit = commit_of(findings, id, fid);
            let i = commit.and_then(|c| commits.iter().position(|h| *h == c));
            (i, format!("review {fid} {}", class.word()))
        })
        .collect()
}

// THE REVIEW'S CHANGES EJECTED BEFORE A BISECTION (464 T20, T32): a red whose review units the gate's red leaves unplaced or on
// several changes, and that no fix-up took, is not bisected while a finding names a change of the set - a bisection gates prefixes
// and reads no review unit, so it pushed one with the finding open (batch lane-15, 2026-11-29) - but each such change ejected first,
// its review units its own, and the rest run again. None such: the bisection goes on as before.
pub(in crate::run) fn first_out(r: &Redden) -> Vec<(usize, Vec<String>)> {
    let mut on = Vec::new();
    ride(&mut on, &r.review);
    on
}

// What a gated attempt that exited `code` with `output` is read as.
#[derive(Debug, PartialEq, Eq)]
pub(in crate::run) enum After<'a> {
    // no red: the tree's gate lock (464 T88) or the disk floor (477 T755) refused the gate
    Stopped(Stop<'a>),
    // a red for its ejection or its fix-up
    Red,
    // its first-pass refusal, read as `make land`'s is
    Refused,
}

pub(in crate::run) fn after<'a>(
    code: i32,
    output: &'a str,
    refused: &attribute::Refusal,
) -> After<'a> {
    match (stop_of(output), refused) {
        (Some(stop), _) if code != 0 => After::Stopped(stop),
        (_, attribute::Refusal::None) => After::Red,
        _ => After::Refused,
    }
}

// The marks of the `beside` line of a gate that exited `done` with `output`, main holding the batch's every change by then (`over`,
// 468 T166): `dropped` - read neither green nor red - where main took them all or the tree's lock or the disk floor refused the gate
// (the attempt's landing gates afresh); `superseded` where main took them all.
pub(in crate::run) fn marks(done: i32, output: &str, over: bool) -> Vec<&'static str> {
    let refused = done != 0 && stop_of(output).is_some();
    let dropped = (refused || over).then_some("dropped");
    let superseded = over.then_some("superseded");
    dropped.into_iter().chain(superseded).collect()
}

#[cfg(test)]
mod tests;
