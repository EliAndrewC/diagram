// What a gated attempt comes to: a snapshot batch's candidate gated alone under its review ([`super::gated`]), or the gate run
// beside the review ([`super::beside_gate`]), read from what the two `make`s returned. It makes no file, git or `make` call of its
// own, so each reading is tested on an attempt's text held in memory.

use crate::attribute::{self, Change, Red, Verdict};
use crate::run::attempt::{stop_of, Stop};
use crate::run::{fixup, Redden};
use karo_gate_reviews::reviews::tier_review::State;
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

// The attempt's exit, from the first pass's `first` and the gate's `done`: the gate's where it is red, else the first pass's.
//
// While batch `id`'s review is `red` (its state, not the row's text), its findings ride as the review's units. So the plan gate's
// row naming the batch is dropped from `reds`, whatever of its wording the first pass's cut left: kept, it would be a refusal
// naming no change, which stops the runner. A first pass that this row alone refused reads as clean, 0.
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

    // The reds `reds` read against the set's `changes`, `own` the fix-up's own among them (`fixup::own`). The first pass's rows are
    // read against `blamed`: those changes with each failing line's file left to its last writer alone (`last_wrote::narrowed`).
    pub(in crate::run) fn of(
        reds: &[Red],
        changes: &[Change],
        blamed: &[Change],
        own: Vec<String>,
    ) -> Self {
        Self {
            units: reds.iter().map(|r| r.unit.clone()).collect(),
            one_pass: fixup::one_pass(reds),
            verdict: attribute::attribute(reds, changes),
            own,
            stray: fixup::stray(reds, changes),
            refused: attribute::refusal(reds, blamed),
        }
    }

    // With the review's units `rides`: each is one that a single fix-up pass answers, and is placed on the change its finding
    // names.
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

// The review's changes, which are ejected before a bisection. A bisection gates prefixes and reads no review unit, so it could push
// one with a finding open. A red that no fix-up took, and whose gate units are placed on no change or on several, therefore ejects
// each change of the set that a finding names, with its review units, and the rest run again. Where no finding names a change of
// the set, the bisection goes on.
pub(in crate::run) fn first_out(r: &Redden) -> Vec<(usize, Vec<String>)> {
    let mut on = Vec::new();
    ride(&mut on, &r.review);
    on
}

// What a gated attempt that exited `code` with `output` is read as.
#[derive(Debug, PartialEq, Eq)]
pub(in crate::run) enum After<'a> {
    // no red: the tree's gate lock or the disk floor refused the gate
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

// The marks of the `beside` line of a gate that exited `done` with `output`, `over` where main held the batch's every change by
// then. `dropped`, read neither green nor red, where main took them all, or where the tree's lock or the disk floor refused the
// gate (the attempt's landing gates afresh); `superseded` where main took them all.
pub(in crate::run) fn marks(done: i32, output: &str, over: bool) -> Vec<&'static str> {
    let refused = done != 0 && stop_of(output).is_some();
    let dropped = (refused || over).then_some("dropped");
    let superseded = over.then_some("superseded");
    dropped.into_iter().chain(superseded).collect()
}

#[cfg(test)]
mod tests;
