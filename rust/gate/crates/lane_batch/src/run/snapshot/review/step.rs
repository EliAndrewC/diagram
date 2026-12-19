// THE REVIEW STEP'S SEAM (feature 491 T04; plan D1, D6, `plan/m1-runner-run.md`'s "The seam"): what an attempt of the snapshot batch
// asks of its tier review ([`super::ask`]'s doc), as [`crate::run::seam`]'s loop - the reader's [`Desc`], the decider [`next`], the
// actor [`super::act`]. The order is the run's own, unchanged:
//
// 1. a red review whose fix-up arrived, that commit's check not recorded (464 T28): the check owed, the gate run beside it (464 T66);
// 2. an owed review: its line written, the gate run beside it; a line said before writes nothing and gates nothing again;
// 3. a green review: the landing, on the green gate beside it where one stands (468 T215), or that gate's red read;
// 4. a red review with the fix-up spent (468 T157): a finding no ejection takes out of the candidate ends the batch, the gate beside
//    the check dropped; else the findings on changes of the set gated and placed; none, the landing;
// 5. a red review: its findings but those on a change the batch ejected (464 T32), gated with the candidate; none, the landing.
//
// The readings of the lane's log beside it are decided here too: whether a held batch still waits for its reply ([`waiting`]), the
// units a reply adds to a fix-up owed beside it ([`reply`]), and the gate beside the review an attempt may read ([`standing`]).

use l7r_gate_reviews::reviews::tier_review::{self, Class, State};
use l7r_shared::lane_log;
use serde_json::Value;

use crate::lines::{BESIDE, FIELD, FIXUP};
use crate::log::{Batch, BatchState};
use crate::run::seam::Action;

// Open findings, by id.
pub(in crate::run) type Found = Vec<(String, Class)>;

// An open finding and where its commit stands: a change of the set, one the batch ejected, one the candidate holds.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(in crate::run) struct Open {
    pub id: String,
    pub class: Class,
    pub change: bool,
    pub ejected: bool,
    pub held: bool,
}

// The fix-up's commit: whether its check is recorded (or it was voided), and whether an `owed` line asks that check already.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(in crate::run) struct Arrived {
    pub commit: String,
    pub checked: bool,
    pub said: bool,
}

// The gate beside the review this attempt may read ([`standing`]): its attempt's number, and whether it was red.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(in crate::run) struct Beside {
    pub n: Option<u64>,
    pub red: bool,
}

// THE DESCRIPTION the reader reads before the step.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(in crate::run) struct Desc {
    pub state: State,
    // an `owed` line asks the review already
    pub said: bool,
    pub fix: Option<Arrived>,
    pub spent: bool,
    pub open: Vec<Open>,
    pub beside: Option<Beside>,
}

// What the actor does, one call each.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(in crate::run) enum Do {
    // the review's bundle and `owed` line, or this fix-up commit's check's
    Say(Option<String>),
    // the gate run beside what was just said
    Beside(Option<String>),
    // the gate beside the fix-up's check dropped
    Drop,
}

// What each call returned.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(in crate::run) enum Outcome {
    Said(Option<String>),
    Gated,
    Dropped,
}

// How the step ends.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(in crate::run) enum Fin {
    // the batch held open
    Owed,
    // `make land`, on this green gate beside the review
    Land(Option<u64>),
    // the candidate gated alone, read with this review
    Gate(State),
    // the batch ends, these findings its repair
    Spent(Found),
}

// THE DECIDER: the next call after `outs`, or the step's end (the module's doc, 1 to 5).
pub(in crate::run) fn next(d: &Desc, outs: &[Outcome]) -> Action<Do, Fin> {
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

// The review (`of` none) or a fix-up's check asked once: said before, the batch is held as it is.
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

// The findings that hold the attempt: with the fix-up spent those on a change of the set, before it all but an ejected change's.
fn red(d: &Desc) -> Fin {
    let standing = those(&d.open, |o| if d.spent { o.change } else { !o.ejected });
    if standing.is_empty() {
        land(d)
    } else {
        Fin::Gate(State::Red(standing))
    }
}

// The landing, unless the gate beside the review was red: that red read, no landing run, which would gate the same tree again.
fn land(d: &Desc) -> Fin {
    match &d.beside {
        Some(b) if b.red => Fin::Gate(State::Green),
        b => Fin::Land(b.as_ref().and_then(|b| b.n)),
    }
}

// The commit batch `id`'s finding `fid` is on, read from the `findings` log.
pub(in crate::run) fn commit_of(findings: &[Value], id: &str, fid: &str) -> Option<String> {
    let line = findings
        .iter()
        .find(|x| x["event"] == "finding" && x["batch"] == id && x["id"] == fid)?;
    line["commit"].as_str().map(str::to_owned)
}

// Whether batch `id` already has its `owed` line for the review (`fixup` none) or for the fix-up `fixup`'s check.
pub(in crate::run) fn said(lane: &[Value], id: &str, fixup: Option<&str>) -> bool {
    lane.iter().any(|x| {
        x["event"] == "owed"
            && x["batch"] == id
            && x[FIELD].is_string()
            && fixup.is_none_or(|c| x[FIXUP] == c)
    })
}

// The gate beside the review that attempt `n` of batch `id` may read: the batch's last `beside` line, where it is of attempt `n` (no
// `run` line has read it), over the tree the attempt gates (its `head` the candidate's now - a gate over a tree since moved is
// never read: SC-008's "exactly what lands") and not dropped.
pub(in crate::run) fn standing<'a>(
    lane: &'a [Value],
    id: &str,
    n: usize,
    head: &str,
) -> Option<&'a Value> {
    let mut beside = lane.iter().rev();
    let last = beside.find(|x| x["event"] == BESIDE && x["batch"] == id)?;
    (last["n"] == n && last["dropped"] != true && last["head"] == head).then_some(last)
}

// The batch's last `owed` line holding a review: the review's own, or a fix-up check's (its [`FIXUP`]).
fn asked(b: &Batch) -> Option<&Value> {
    let mut lines = b.lines.iter().rev();
    lines.find(|x| x["event"] == "owed" && x[FIELD].is_string())
}

// Whether the open batch `b` waits for its review's reply ([`super::waits`]'s doc), read from the `findings` log.
pub(in crate::run) fn waiting(b: &Batch, findings: &[Value]) -> bool {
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

// The reply's units for a fix-up owed beside the review ([`super::reply_units`]'s doc), from the `findings` log and the `lane`'s.
pub(in crate::run) fn reply(b: &Batch, findings: &[Value], lane: &[Value]) -> Vec<String> {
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
