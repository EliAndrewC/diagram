// The decisions of a batch of develop's own commits ([`super`]): whether its last red still holds `develop`, which commits its
// review reads, what an attempt asks of its candidate, and what its gate comes to. They are functions of what the caller read, so
// they are tested with no git and no `make`.

use karo_gate_reviews::reviews::tier_review::State;
use serde_json::Value;

use super::super::{ALONE, REVIEW_ONLY};
use crate::place::Place;
use crate::run::attempt::{stop_of, Stop};
use crate::{attribute, log};

// The last batch formed alone, where it ended with nothing landed: its id and the snapshot it froze.
pub(super) fn last_red(lane: &[Value]) -> Option<(String, String)> {
    let own = |b: &log::Batch| b.lines.first().is_some_and(|x| x[ALONE] == true);
    let b = log::batches(lane).into_iter().rev().find(own)?;
    let none = |x: &Value| x["landed"].as_array().is_some_and(Vec::is_empty);
    let red = b.lines.iter().any(|x| x["event"] == "landed" && none(x));
    let snapshot = b.lines[0]["snapshot"].as_str().unwrap_or_default();
    (red && !b.open()).then(|| (b.id.clone(), snapshot.to_owned()))
}

// What [`super::unfixed`] read of that batch: whether `origin/main` holds its snapshot, whether `develop` stands at it, its repair,
// whether that is open, and whether its answer is on `develop`.
#[expect(
    clippy::struct_excessive_bools,
    reason = "a reading of five facts the rule asks together, each its own yes or no"
)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Last {
    pub id: String,
    pub landed: bool,
    pub here: bool,
    pub entry: Option<String>,
    pub open: bool,
    pub reached: bool,
}

// Whether nothing still has to reach `develop` of `pool`'s answers to repair `entry`: there is none, one is a `moot` line, or
// `held` says that `develop` holds one's commit.
pub(super) fn reached(pool: &[Value], entry: Option<&str>, held: &dyn Fn(&str) -> bool) -> bool {
    let own = |x: &&Value| entry.is_some_and(|r| x["repair_of"] == r);
    let answers: Vec<&Value> = pool.iter().filter(own).collect();
    let moot = |x: &Value| x["event"] == karo_lane::lane_log::MOOT;
    let on = |x: &Value| x["commit"].as_str().is_some_and(held);
    answers.is_empty() || answers.iter().any(|x| moot(x) || on(x))
}

// The hold after a red ([`super::unfixed`]): the batch's id and why it holds, or none.
pub(super) fn unfixed(b: &Last) -> Option<(String, String)> {
    let rest = match &b.entry {
        _ if b.landed => return None,
        None if b.here => "its integrate repair moves develop".to_owned(),
        Some(r) if b.open => format!("its integrate repair {r} is unanswered, and no move of develop forms a batch over the same code until it is"),
        Some(r) if !b.reached => {
            format!("its integrate repair {r} is handed in, its commit not on develop yet")
        }
        _ => return None,
    };
    let id = &b.id;
    let why = format!("its batch {id}, formed from develop's own commits, ended red - {rest}");
    Some((id.clone(), why))
}

// The commits of `chain` the review reads: `review`'s, and each other but the `merges` whose `files` (one a line) name an engine path.
pub(super) fn own(
    chain: Vec<String>,
    merges: &[String],
    review: &[String],
    files: &dyn Fn(&str) -> String,
) -> Vec<String> {
    let engine = |c: &String| files(c).lines().any(karo_gate_tree::delta::is_engine);
    chain
        .into_iter()
        .filter(|c| review.contains(c) || (!merges.contains(c) && engine(c)))
        .collect()
}

// The feature the first integrate repair among the batch's reviewed commits names in `pool` (its `detail`'s first word), `lines` the
// batch's own.
pub(super) fn named(lines: &[Value], pool: &[Value]) -> Option<String> {
    let commits = lines.first()?[REVIEW_ONLY].as_array()?;
    let own = |x: &&Value| {
        x["event"] == "done" && x["repair_of"].is_string() && commits.contains(&x["commit"])
    };
    let word = |x: &Value| Some(x["detail"].as_str()?.split_whitespace().next()?.to_owned());
    pool.iter().filter(own).find_map(word)
}

// What an attempt asks of its candidate.
#[derive(Debug, PartialEq, Eq)]
pub(super) enum Ask {
    // main could not be merged into it, which ends the batch with a repair `why` `main`
    Main,
    // its tier review is owed: asked for now (`Owe`), or asked for before and waited for (`Wait`)
    Owe,
    Wait,
    // its review is red, in these units
    Red(Vec<String>),
    Gate,
}

// What is asked of the candidate, `merged` whether main is in it, `state` its review's (none where the tier asks for none), `said`
// whether the review was asked for before.
pub(super) fn ask(merged: bool, state: Option<State>, said: bool) -> Ask {
    match state {
        _ if !merged => Ask::Main,
        Some(State::Owed) if said => Ask::Wait,
        Some(State::Owed) => Ask::Owe,
        Some(red @ State::Red(_)) => Ask::Red(red.units()),
        Some(State::Green) | None => Ask::Gate,
    }
}

// The units that a gate which exited `code` is red in, read from its Phase lines over `span` and from its output; none where it is
// no red.
pub(super) fn units(
    code: i32,
    events: &[Value],
    span: (&str, &str),
    place: &Place,
    output: &str,
) -> Vec<String> {
    if code <= 0 {
        return Vec::new();
    }
    let reds = attribute::reds(events, span, place, output);
    reds.into_iter().map(|r| r.unit).collect()
}

// A gate as it ran: its exit (-1: it could not start, or was killed), its attempt's file, its output and its red units.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Ran {
    pub code: i32,
    pub at: String,
    pub output: String,
    pub red: Vec<String>,
}

// What a gate comes to.
#[derive(Debug, PartialEq, Eq)]
pub(super) enum After<'a> {
    Killed,
    // the lock of the tree's gate or the floor of free disk space refused it, which is no red
    Refused(Stop<'a>),
    Red(Vec<String>),
    Green,
}

pub(super) fn after(ran: &Ran) -> After<'_> {
    match (ran.code, stop_of(&ran.output)) {
        (0, _) => After::Green,
        (-1, _) => After::Killed,
        (_, Some(stop)) => After::Refused(stop),
        (code, None) if ran.red.is_empty() => After::Red(vec![format!("make done exit {code}")]),
        _ => After::Red(ran.red.clone()),
    }
}

#[cfg(test)]
mod tests;
