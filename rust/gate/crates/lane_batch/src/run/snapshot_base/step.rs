// What an attempt of the snapshot batch asks of its tier review, as a loop of [`crate::run::seam`]: the reader's [`Desc`] and the
// decider [`next`]. The actor, and the account of the review itself, are in
// `rust/gate/crates/lane_snapshot/src/run/snapshot/review.rs`. The cases:
//
// 1. A red review whose fix-up arrived, that commit's check not recorded: the check is owed, and the gate runs beside it.
// 2. An owed review: its line is written and the gate runs beside it. A line said before writes nothing and gates nothing again.
// 3. A green review: the landing, on the green gate beside the review where one stands; where that gate was red, its red is read.
// 4. A red review with the fix-up spent: a finding that no ejection takes out of the candidate ends the batch, and the gate beside
//    the check is dropped. Otherwise the findings on changes of the set are gated with the candidate and placed; with none, the
//    landing.
// 5. A red review with the fix-up not spent: its findings, but those on a change the batch ejected, are gated with the candidate;
//    with none, the landing.
//
// Three readings of the lane's log are decided here too: whether a held batch still waits for its reply ([`waiting`]), the units
// that a reply adds to a fix-up owed beside it ([`reply`]), and the gate beside the review that an attempt may read
// ([`standing`]).

use karo_gate_reviews::reviews::tier_review::{self, Class, State};
use karo_lane::lane_log;
use serde_json::Value;

use crate::lines::{BESIDE, FIELD, FIXUP};
use crate::log::{Batch, BatchState};
use crate::run::seam::Action;

// Open findings, by id.
pub type Found = Vec<(String, Class)>;

// An open finding and where its commit stands: whether it is a change of the set, one the batch ejected, or one the candidate
// holds.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Open {
    pub id: String,
    pub class: Class,
    pub change: bool,
    pub ejected: bool,
    pub held: bool,
}

// The fix-up's commit: whether its check is recorded (or the commit was voided), and whether an `owed` line asks for that check
// already.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Arrived {
    pub commit: String,
    pub checked: bool,
    pub said: bool,
}

// The gate beside the review this attempt may read ([`standing`]): its attempt's number, and whether it was red.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Beside {
    pub n: Option<u64>,
    pub red: bool,
}

// What the reader reads before the step.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Desc {
    pub state: State,
    // whether an `owed` line asks for the review already
    pub said: bool,
    pub fix: Option<Arrived>,
    pub spent: bool,
    pub open: Vec<Open>,
    pub beside: Option<Beside>,
}

// What the actor does, one call each.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Do {
    // the review's bundle and `owed` line, or those of this fix-up commit's check
    Say(Option<String>),
    // the gate run beside what was just said
    Beside(Option<String>),
    // the gate beside the fix-up's check dropped
    Drop,
}

// What each call returned.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outcome {
    Said(Option<String>),
    Gated,
    Dropped,
}

// How the step ends.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Fin {
    // the batch held open
    Owed,
    // `make land`, on the green gate of this number beside the review, where one stands
    Land(Option<u64>),
    // the candidate gated alone, read with this review
    Gate(State),
    // the batch ends, with these findings its repair
    Spent(Found),
}

// The next call after `outs`, or the step's end, by the cases of the file's opening comment.
#[must_use]
pub fn next(d: &Desc, outs: &[Outcome]) -> Action<Do, Fin> {
    match outs.last() {
        None => first(d),
        Some(Outcome::Said(of)) => Action::Do(Do::Beside(of.clone())),
        Some(Outcome::Gated) => Action::End(Fin::Owed),
        Some(Outcome::Dropped) => Action::End(Fin::Spent(stuck(&d.open))),
    }
}

fn first(d: &Desc) -> Action<Do, Fin> {
    let unchecked = d.fix.as_ref().filter(|f| !f.checked);
    match (&d.state, unchecked) {
        (State::Owed, _) => owe(d.said, None),
        (State::Green, _) => Action::End(land(d)),
        (State::Red(_), Some(f)) => owe(f.said, Some(f.commit.clone())),
        (State::Red(_), None) if d.spent && !stuck(&d.open).is_empty() => Action::Do(Do::Drop),
        (State::Red(_), None) => Action::End(red(d)),
    }
}

// The review (`of` none) or a fix-up's check, asked for once: where it was asked before, the batch is held as it is.
fn owe(said: bool, of: Option<String>) -> Action<Do, Fin> {
    if said {
        Action::End(Fin::Owed)
    } else {
        Action::Do(Do::Say(of))
    }
}

// The findings `keep` keeps.
fn those(open: &[Open], keep: impl Fn(&Open) -> bool) -> Found {
    let kept = open.iter().filter(|o| keep(o));
    kept.map(|o| (o.id.clone(), o.class)).collect()
}

// The findings no ejection takes out: on a commit the candidate holds that is no change of the set and was not ejected.
fn stuck(open: &[Open]) -> Found {
    those(open, |o| !o.change && !o.ejected && o.held)
}

// The findings that hold the attempt: with the fix-up spent, those on a change of the set; before that, all but an ejected
// change's.
fn red(d: &Desc) -> Fin {
    let standing = those(&d.open, |o| if d.spent { o.change } else { !o.ejected });
    if standing.is_empty() {
        land(d)
    } else {
        Fin::Gate(State::Red(standing))
    }
}

// The landing, unless the gate beside the review was red. That red is then read and nothing lands, since a landing would gate the
// same tree again.
fn land(d: &Desc) -> Fin {
    match &d.beside {
        Some(b) if b.red => Fin::Gate(State::Green),
        b => Fin::Land(b.as_ref().and_then(|b| b.n)),
    }
}

// The commit batch `id`'s finding `fid` is on, read from the `findings` log.
pub fn commit_of(findings: &[Value], id: &str, fid: &str) -> Option<String> {
    let line = findings
        .iter()
        .find(|x| x["event"] == "finding" && x["batch"] == id && x["id"] == fid)?;
    line["commit"].as_str().map(str::to_owned)
}

// Whether batch `id` already has its `owed` line for the review (`fixup` none) or for the check of the fix-up `fixup`.
#[must_use]
pub fn said(lane: &[Value], id: &str, fixup: Option<&str>) -> bool {
    lane.iter().any(|x| {
        x["event"] == "owed"
            && x["batch"] == id
            && x[FIELD].is_string()
            && fixup.is_none_or(|c| x[FIXUP] == c)
    })
}

// The gate beside the review that attempt `n` of batch `id` may read: the batch's last `beside` line, where it is of attempt `n`
// (so no `run` line has read it), was not dropped, and gated the tree the attempt gates (its `head` the candidate's now). A gate
// over a tree that has since moved is never read, since it did not judge exactly what lands.
#[must_use]
pub fn standing<'a>(lane: &'a [Value], id: &str, n: usize, head: &str) -> Option<&'a Value> {
    let mut beside = lane.iter().rev();
    let last = beside.find(|x| x["event"] == BESIDE && x["batch"] == id)?;
    (last["n"] == n && last["dropped"] != true && last["head"] == head).then_some(last)
}

// The batch's last `owed` line that names a review: the review's own, or a fix-up check's (its [`FIXUP`]).
fn asked(b: &Batch) -> Option<&Value> {
    let mut lines = b.lines.iter().rev();
    lines.find(|x| x["event"] == "owed" && x[FIELD].is_string())
}

// Whether the open batch `b` waits for its review's reply, as [`super::waits`] says, read from the `findings` log.
#[must_use]
pub fn waiting(b: &Batch, findings: &[Value]) -> bool {
    let owed = || tier_review::state(findings, &b.id) == State::Owed;
    let line = asked(b);
    match b.state {
        BatchState::Fixing => line.is_some_and(|x| x[FIXUP].is_null()) && owed(),
        BatchState::Reviewing => match line.and_then(|x| x[FIXUP].as_str()) {
            Some(commit) => !tier_review::checked(findings, &b.id, commit),
            None => owed(),
        },
        _ => false,
    }
}

// The units a red reply adds to a fix-up owed beside the review, as [`super::reply_units`] says, from the `findings` log and the
// `lane`'s.
#[must_use]
pub fn reply(b: &Batch, findings: &[Value], lane: &[Value]) -> Vec<String> {
    let own = asked(b).is_some_and(|x| x[FIXUP].is_null());
    match tier_review::state(findings, &b.id) {
        State::Red(open) if own && b.state == BatchState::Fixing => {
            let on = |f: &str| commit_of(findings, &b.id, f);
            let stands = |f: &str| on(f).is_none_or(|c| !lane_log::ejected(&c, lane));
            State::Red(open.into_iter().filter(|(f, _)| stands(f)).collect()).units()
        }
        _ => Vec::new(),
    }
}

#[cfg(test)]
mod tests;
